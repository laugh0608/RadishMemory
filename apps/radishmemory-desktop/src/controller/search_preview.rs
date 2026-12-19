//! Byte ranges in the verified, original strings. The worker builds result
//! previews. The reader only needs to scan the currently displayed excerpt.
use super::{EXCERPT_CHARACTERS, SourceSearchResult};
use radishmemory_application::{SourceMatchKind, literal_query_terms};
use std::ops::Range;

#[derive(Clone)]
pub(crate) struct SearchPreview {
    pub title_matches: Vec<Range<usize>>,
    pub body: Vec<PreviewPart>,
}

#[derive(Clone)]
pub(crate) struct PreviewPart {
    pub bytes: Range<usize>,
    pub lines: Vec<PreviewLine>,
}

#[derive(Clone)]
pub(crate) struct PreviewLine {
    // The line is relative to the fragment. Highlights are relative to this line.
    pub bytes: Range<usize>,
    pub matches: Vec<Range<usize>>,
}

impl SearchPreview {
    fn lines(&self) -> impl Iterator<Item = &PreviewLine> {
        self.body.iter().flat_map(|part| &part.lines)
    }

    pub(crate) fn first_body_match(&self) -> Option<usize> {
        self.lines()
            .find_map(|line| line.matches.first().map(|hit| line.bytes.start + hit.start))
    }

    pub(super) fn matched_line(&self, start: usize) -> Option<&PreviewLine> {
        self.lines()
            .find(|line| line.bytes.start == start && !line.matches.is_empty())
    }
}

// Split only at source line endings. Wrapping and the UI's ellipses must never
// change which bytes a click will open. A clipped line starts at its visible edge.
fn preview_part(text: &str, bytes: Range<usize>, terms: &[&str]) -> PreviewPart {
    let slice = &text[bytes.clone()];
    let mut hits = matches(slice, terms).into_iter().peekable();
    let mut lines = Vec::new();
    let mut start = 0;
    while start < slice.len() {
        let end = slice[start..]
            .find(['\r', '\n'])
            .map_or(slice.len(), |i| start + i);
        let matches = std::iter::from_fn(|| hits.next_if(|hit| hit.start < end))
            .map(|hit| hit.start - start..hit.end - start)
            .collect();
        lines.push(PreviewLine {
            bytes: bytes.start + start..bytes.start + end,
            matches,
        });
        start = end
            + if slice[end..].starts_with("\r\n") {
                2
            } else {
                1
            };
    }
    PreviewPart { bytes, lines }
}

fn terms(query: &str) -> Vec<&str> {
    let mut terms: Vec<_> = literal_query_terms(query)
        .filter(|part| part.chars().any(char::is_alphanumeric))
        .collect();
    terms.sort_unstable();
    terms.dedup();
    terms
}

pub(super) fn excerpt_matches(query: &str, text: &str) -> Vec<Range<usize>> {
    matches(text, &terms(&query.to_ascii_lowercase()))
}

pub(super) fn previews(query: &str, results: &[SourceSearchResult]) -> Vec<SearchPreview> {
    let query = query.to_ascii_lowercase();
    let terms = terms(&query);
    results
        .iter()
        .map(|hit| {
            let title = hit.title().map_or("", |title| title.as_str());
            let content = hit.content().as_str();
            let body = preview_ranges(content, &terms, hit.match_kind())
                .into_iter()
                .map(|bytes| preview_part(content, bytes, &terms))
                .collect();
            SearchPreview {
                title_matches: matches(title, &terms),
                body,
            }
        })
        .collect()
}

fn preview_ranges(text: &str, terms: &[&str], kind: SourceMatchKind) -> Vec<Range<usize>> {
    let head = window(text, 0);
    if head.end == text.len() || kind == SourceMatchKind::Title {
        return vec![head];
    }
    // Find the outer hits without allocating a range for every occurrence.
    // ASCII folding preserves all original byte positions.
    let lower = text.to_ascii_lowercase();
    let first_in = |slice: &str| {
        terms
            .iter()
            .filter_map(|term| {
                let start = slice.find(term)?;
                Some(start..start + term.len())
            })
            .min_by_key(|r| r.start)
    };
    let last = terms
        .iter()
        .filter_map(|term| {
            let start = lower.rfind(term)?;
            Some(start..start + term.len())
        })
        .max_by_key(|r| r.end);
    let Some(last) = last.filter(|hit| hit.end > head.end) else {
        return vec![head];
    };
    let Some(first) = first_in(&lower) else {
        return vec![head];
    };
    let first_len = text[first.clone()].chars().count();
    let before = text[..first.start]
        .char_indices()
        .rev()
        .take(32.min(EXCERPT_CHARACTERS.saturating_sub(first_len)))
        .last()
        .map_or(first.start, |(i, _)| i);
    let contiguous = window(text, before);
    if last.end <= contiguous.end {
        return vec![contiguous];
    }

    // Keep the first and final clues, plus one intervening hit if space permits.
    // Never split a long literal just to make room for more snippets.
    let last_len = text[last.clone()].chars().count();
    if first_len + last_len > EXCERPT_CHARACTERS {
        return vec![contiguous];
    }
    let limit = EXCERPT_CHARACTERS / 3;
    let left = matching_line(text, &first, limit.min(EXCERPT_CHARACTERS - last_len));
    let remaining = EXCERPT_CHARACTERS - text[left.clone()].chars().count();
    let right = matching_line(text, &last, limit.min(remaining));
    let middle = lower.get(left.end..right.start).and_then(|gap| {
        let hit = first_in(gap)?;
        let budget = remaining - text[right.clone()].chars().count();
        if gap[hit.clone()].chars().count() > budget {
            return None;
        }
        let line = matching_line(gap, &hit, budget);
        Some(left.end + line.start..left.end + line.end)
    });
    let mut parts = vec![left];
    for part in middle.into_iter().chain([right]) {
        if let Some(prev) = parts.last_mut()
            && prev.end >= part.start
        {
            prev.end = prev.end.max(part.end);
        } else {
            parts.push(part);
        }
    }
    parts
}

fn matching_line(text: &str, hit: &Range<usize>, limit: usize) -> Range<usize> {
    let spare = limit.saturating_sub(text[hit.clone()].chars().count());
    let mut before = text[..hit.start]
        .chars()
        .rev()
        .take_while(|c| !matches!(c, '\r' | '\n'));
    let mut start = hit.start;
    let mut remaining = spare;
    for c in before.by_ref().take(spare.min(40)) {
        start -= c.len_utf8();
        remaining -= 1;
    }
    let after = text[hit.end..]
        .chars()
        .take(remaining)
        .take_while(|c| !matches!(c, '\r' | '\n'));
    let mut end = hit.end;
    for c in after {
        end += c.len_utf8();
        remaining -= 1;
    }
    // Near the line end, spend unused space on the lead-in identifying the source.
    start -= before.take(remaining).map(char::len_utf8).sum::<usize>();
    start..end
}

pub(super) fn window(text: &str, start: usize) -> Range<usize> {
    let end = text[start..]
        .char_indices()
        .nth(EXCERPT_CHARACTERS)
        .map_or(text.len(), |(offset, _)| start + offset);
    start..end
}

// ASCII folding preserves every UTF-8 byte offset. Merge touching and overlapping
// terms so styling never duplicates text or splits a character.
fn matches(text: &str, terms: &[&str]) -> Vec<Range<usize>> {
    let lower = text.to_ascii_lowercase();
    let mut ranges = Vec::new();
    for term in terms {
        let mut cursor = 0;
        while let Some(offset) = lower[cursor..].find(term) {
            let start = cursor + offset;
            ranges.push(start..start + term.len());
            cursor = start + term.chars().next().unwrap().len_utf8();
        }
    }
    ranges.sort_unstable_by_key(|range| range.start);
    let mut merged: Vec<Range<usize>> = Vec::new();
    for range in ranges {
        if let Some(last) = merged.last_mut()
            && range.start <= last.end
        {
            last.end = last.end.max(range.end);
        } else {
            merged.push(range);
        }
    }
    merged
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_literals_preserve_original_unicode_and_case() {
        let text = "🌉灯灯灯与API";
        let ranges = matches(text, &["灯灯", "api"]);
        assert_eq!(
            ranges.iter().map(|r| &text[r.clone()]).collect::<Vec<_>>(),
            ["灯灯灯", "API"]
        );
        assert!(matches("café", &["cafe"]).is_empty());
    }

    #[test]
    fn repeated_lines_keep_distinct_utf8_positions_across_mixed_line_endings() {
        let line = "🌉集合";
        let text = format!("前缀{line}\r\n\n空白\r{line}\n{line}");
        let preview = SearchPreview {
            title_matches: vec![],
            body: vec![preview_part(&text, "前缀".len()..text.len(), &["集合"])],
        };
        let starts: Vec<_> = text.match_indices(line).map(|(i, _)| i).collect();
        assert_eq!(preview.first_body_match(), text.find("集合"));
        assert_eq!(preview.lines().count(), 5);
        for offset in 0..=text.len() {
            assert_eq!(
                preview
                    .matched_line(offset)
                    .map(|line| offset + line.matches[0].start),
                starts.contains(&offset).then_some(offset + "🌉".len())
            );
        }
        for row in preview.lines().filter(|r| !r.matches.is_empty()) {
            let content = &text[row.bytes.clone()];
            assert_eq!(content, line);
            assert_eq!(&content[row.matches[0].clone()], "集合");
        }
    }

    #[test]
    fn content_preview_respects_unicode_boundaries() {
        let content = "萝".repeat(401);
        let preview = &content[window(&content, 0)];
        assert_eq!(preview.chars().count(), 400);
        assert_eq!(&content[preview.len()..], "萝");
    }

    #[test]
    fn separated_lines_keep_original_offsets_and_drop_unmatched_context() {
        let gap = "无关".repeat(250);
        let text = format!("首行API\r\n{gap}\n中间🌉线盘和Api\n{gap}\n末行线盘。");
        let parts = preview_ranges(&text, &["api", "线盘"], SourceMatchKind::TitleAndBody);
        assert_eq!(
            parts.iter().map(|r| &text[r.clone()]).collect::<Vec<_>>(),
            ["首行API", "中间🌉线盘和Api", "末行线盘。"]
        );
        assert!(parts.windows(2).all(|pair| pair[0].end < pair[1].start));
        let head = window(&text, 0);
        assert_eq!(
            preview_ranges(&text, &["线盘"], SourceMatchKind::Title),
            std::slice::from_ref(&head)
        );
        assert_eq!(
            preview_ranges(&text, &["cafe"], SourceMatchKind::Body),
            [head]
        );
    }

    #[test]
    fn near_end_hits_keep_the_line_prefix_when_it_fits() {
        let prefix = "🌉桥".repeat(30);
        let suffix = "只交甲组。";
        let line = format!("{prefix}{suffix}");
        let text = format!("首行甲组\r\n{}\r\n{line}\r\n无关末行", "前文".repeat(250));
        let parts = preview_ranges(&text, &["甲组"], SourceMatchKind::Body);
        assert_eq!(parts.len(), 2);
        assert_eq!(&text[parts[1].clone()], line);

        let hit = line.find("甲组").unwrap();
        let bounded = matching_line(&line, &(hit..hit + "甲组".len()), 50);
        let snippet = &line[bounded];
        assert_eq!(snippet.chars().count(), 50);
        assert!(snippet.ends_with(suffix));
    }

    #[test]
    fn dense_and_long_matches_stay_bounded_without_duplicate_or_split_characters() {
        let text = "桥".repeat(1200);
        for len in [1, 2, 130, 170, 200, 201, 400, 401] {
            let term = "桥".repeat(len);
            let parts = preview_ranges(&text, &[&term], SourceMatchKind::Body);
            assert!((1..=3).contains(&parts.len()));
            assert!(parts.windows(2).all(|pair| pair[0].end < pair[1].start));
            assert!(
                parts
                    .iter()
                    .map(|r| text[r.clone()].chars().count())
                    .sum::<usize>()
                    <= EXCERPT_CHARACTERS
            );
            if len <= EXCERPT_CHARACTERS {
                assert!(parts.iter().all(|r| text[r.clone()].contains(&term)));
            }
        }
        let clipped = format!("{}线盘交接", "前".repeat(399));
        let parts = preview_ranges(&clipped, &["线盘"], SourceMatchKind::Body);
        assert_eq!(parts.len(), 1);
        assert!(clipped[parts[0].clone()].contains("线盘"));
    }
}
