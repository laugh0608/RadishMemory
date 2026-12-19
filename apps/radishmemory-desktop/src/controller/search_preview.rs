//! Byte ranges in the verified, original strings. The worker builds result
//! previews. The reader only needs to scan the currently displayed excerpt.
use super::{EXCERPT_CHARACTERS, SourceSearchResult};
use radishmemory_application::{SourceMatchKind, literal_query_terms, partial_query_terms};
use std::ops::Range;

#[derive(Clone)]
pub(crate) struct SearchPreview {
    pub title_matches: Vec<Range<usize>>,
    pub body: Vec<PreviewPart>,
    pub unmatched_phrases: Vec<String>,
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

    fn first_hit(&self) -> Option<(&PreviewLine, usize)> {
        self.lines().find_map(|line| {
            let hit = line.matches.first()?;
            Some((line, line.bytes.start + hit.start))
        })
    }

    pub(crate) fn first_body_match(&self) -> Option<usize> {
        self.first_hit().map(|(_, start)| start)
    }

    pub(super) fn comparison_line(
        &self,
        result: &SourceSearchResult,
        anchor: usize,
    ) -> Option<PreviewLine> {
        let SourceMatchKind::PartialBody { start, end } = result.match_kind() else {
            return None;
        };
        let (line, first) = self.first_hit()?;
        if first != anchor {
            return None;
        }
        // The result link may have clipped an earlier weak match to keep the
        // editor on target. Restore that context without highlighting it.
        let bytes = matching_line(result.content().as_str(), &(start..end), EXCERPT_CHARACTERS);
        let shift = line.bytes.start - bytes.start;
        let matches = line
            .matches
            .iter()
            .map(|hit| hit.start + shift..hit.end + shift)
            .collect();
        Some(PreviewLine { bytes, matches })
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

pub(super) fn excerpt_matches(query: &str, text: &str, kind: SourceMatchKind) -> Vec<Range<usize>> {
    match kind {
        SourceMatchKind::PartialTitle => Vec::new(),
        SourceMatchKind::PartialBody { .. } => matches(text, &partial_query_terms(query)),
        _ => matches(text, &terms(&query.to_ascii_lowercase())),
    }
}

// Invert the same literal highlighting on the submitted query. A strong
// template match can still miss the name that distinguishes two records.
fn unmatched_phrases(query: &str, shown: &str, pairs: &[&str]) -> Vec<String> {
    const LABEL_LIMIT: usize = 12;
    let present: Vec<_> = pairs
        .iter()
        .copied()
        .filter(|p| shown.contains(p))
        .collect();
    let mut longest = "";
    let mut first_near = None;
    let mut second_near = None;
    let mut can_pair = true;
    let mut term_count = 0;
    for run in literal_query_terms(query).filter(|run| run.chars().all(char::is_alphanumeric)) {
        let len = run.chars().count();
        if len < 2 {
            continue;
        }
        term_count += 1;
        let mut cursor = 0;
        let mut gap_count = 0;
        for hit in matches(run, &present)
            .into_iter()
            .chain(std::iter::once(run.len()..run.len()))
        {
            let gap = &run[cursor..hit.start];
            cursor = hit.end;
            if gap.is_empty() {
                continue;
            }
            gap_count += 1;
            if gap.chars().nth(1).is_none() {
                if len > LABEL_LIMIT {
                    can_pair = false;
                } else if first_near.is_none() {
                    first_near = Some(run);
                } else if first_near != Some(run) {
                    second_near.get_or_insert(run);
                }
            } else {
                // Only one wholly missing term is unambiguous. Do not
                // invent a keyword boundary inside a longer phrase.
                can_pair &= gap == run && longest.is_empty();
                if gap.len() > longest.len() {
                    longest = gap;
                }
            }
        }
        can_pair &= gap_count <= 1;
    }
    // A missing term can be a requirement (周五) or filler (请问).
    // Keep it in the label even when several other terms almost match.
    let companion = (!longest.is_empty()).then_some(longest).or(second_near);
    if can_pair
        && let (Some(near), Some(other)) = (first_near, companion)
        && !near.contains(other)
        && !other.contains(near)
        && near.chars().count() + other.chars().count() <= LABEL_LIMIT
    {
        // Preserve query order for two near matches. A wholly absent term
        // keeps priority unless the near match is longer.
        return if other == longest && other.chars().count() >= near.chars().count() {
            vec![other.to_owned(), near.to_owned()]
        } else {
            vec![near.to_owned(), other.to_owned()]
        };
    }
    if longest.is_empty() {
        // A shared pair such as 枫组 leaves only 黄 uncovered in 黄枫组.
        // Quote the whole keyword only when the query separates multiple terms.
        return first_near
            .filter(|_| term_count > 1)
            .into_iter()
            .map(str::to_owned)
            .collect();
    }
    let mut chars = longest.chars();
    let mut label: String = chars.by_ref().take(LABEL_LIMIT).collect();
    if chars.next().is_some() {
        label.push('…');
    }
    vec![label]
}

pub(super) fn previews(query: &str, results: &[SourceSearchResult]) -> Vec<SearchPreview> {
    let query = query.to_ascii_lowercase();
    // The worker returns one tier at a time. A non-empty exact result
    // suppresses the partial pass entirely.
    let terms = if results
        .first()
        .is_some_and(|hit| hit.match_kind().is_partial())
    {
        partial_query_terms(&query)
    } else {
        terms(&query)
    };
    results
        .iter()
        .map(|hit| {
            let title = hit.title().map_or("", |title| title.as_str());
            let content = hit.content().as_str();
            let kind = hit.match_kind();
            let body_terms: &[&str] = if kind == SourceMatchKind::PartialTitle {
                &[]
            } else {
                &terms
            };
            let ranges = preview_ranges(content, body_terms, kind);
            let unmatched_phrases = match kind {
                SourceMatchKind::PartialTitle => unmatched_phrases(&query, title, &terms),
                SourceMatchKind::PartialBody { .. } => {
                    unmatched_phrases(&query, &content[ranges[0].clone()], &terms)
                }
                _ => Vec::new(),
            };
            let body = ranges
                .into_iter()
                .map(|bytes| preview_part(content, bytes, body_terms))
                .collect();
            SearchPreview {
                title_matches: matches(title, &terms),
                body,
                unmatched_phrases,
            }
        })
        .collect()
}

fn preview_ranges(text: &str, terms: &[&str], kind: SourceMatchKind) -> Vec<Range<usize>> {
    if let SourceMatchKind::PartialBody { start, end } = kind {
        let mut line = matching_line(text, &(start..end), EXCERPT_CHARACTERS);
        // The editor jumps to the first highlighted word. Do not let an
        // earlier weak occurrence on the same physical line take that focus.
        if terms
            .iter()
            .any(|term| text[line.start..start].contains(term))
        {
            // Restore adjacent letters in a name such as 青枫组 when the
            // ranked hit starts at 枫组. A pair straddling the cut counts too.
            let floor = line.start;
            line.start = start;
            let mut pair_end = start + text[start..end].chars().next().unwrap().len_utf8();
            for (offset, ch) in text[floor..start].char_indices().rev() {
                if !ch.is_alphanumeric() {
                    break;
                }
                let from = floor + offset;
                let pair = &text[from..pair_end];
                if terms.contains(&pair) {
                    line.start = pair_end.min(start);
                    break;
                }
                pair_end = line.start;
                line.start = from;
            }
        }
        return vec![line];
    }
    let head = window(text, 0);
    if head.end == text.len()
        || matches!(kind, SourceMatchKind::Title | SourceMatchKind::PartialTitle)
    {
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
    fn partial_warning_identifies_a_missing_name_without_echoing_markup_or_unbounded_text() {
        let shown = "临溪木作展，蓝桉组的拼花板领取地点为石榴厅西门。";
        for (query, expected) in [
            ("临溪木作展，**石竹组的拼花板领取地点**", Some("石竹")),
            (
                "临溪木作展临时调整安排，蓝桉组的拼花板领取地点",
                Some("临时调整安排"),
            ),
            ("蓝桉组的拼花板领取地点吗", None),
            (
                "蓝桉组的拼花板领取地点，甲乙丙丁戊己庚辛壬癸子丑寅",
                Some("甲乙丙丁戊己庚辛壬癸子丑…"),
            ),
        ] {
            assert_eq!(
                unmatched_phrases(query, shown, &partial_query_terms(query)),
                expected.as_slice()
            );
        }
    }

    #[test]
    fn shared_pairs_do_not_hide_a_distinct_query_term() {
        let shown = "周六，青枫组的风筝材料包领取地点为东楼。";
        for (query, expected) in [
            ("周六 黄枫组 风筝材料包", Some("黄枫组")),
            ("风筝材料包　青枫队", Some("青枫队")),
            ("**黄枫组**，风筝材料包", Some("黄枫组")),
            ("周六 青枫组 风筝材料包", None),
            ("周六 青枫组 的 风筝材料包", None),
            ("黄枫组的风筝材料包领取地点", None),
            ("风筝材料包，**黄枫组的风筝材料包领取地点**", None),
        ] {
            assert_eq!(
                unmatched_phrases(query, shown, &partial_query_terms(query)),
                expected.as_slice(),
                "{query}"
            );
        }
    }

    #[test]
    fn two_distinct_terms_can_be_paired_when_at_least_one_has_a_single_character_gap() {
        let shown = "周六，青枫组的风筝材料包领取地点为东楼。";
        let warnings = |q: &str| unmatched_phrases(q, shown, &partial_query_terms(q));
        for q in [
            "请问 黄枫组 风筝材料包 领取地点",
            "风筝材料包 **黄枫组** 领取地点 请问",
        ] {
            assert_eq!(warnings(q), ["黄枫组", "请问"]);
        }
        assert_eq!(
            warnings("周六 黄枫组 风筝材料包 临时通知"),
            ["临时通知", "黄枫组"]
        );
        assert_eq!(warnings("黄枫组 海棠馆 风筝材料包"), ["海棠馆", "黄枫组"]);
        assert_eq!(warnings("请问 海棠组 风筝材料包"), ["海棠组"]);
        assert_eq!(warnings("黄枫 黄枫组 风筝材料包"), ["黄枫"]);
        assert_eq!(
            warnings("黄枫组 黄枫组 请问 风筝材料包"),
            ["黄枫组", "请问"]
        );
        assert_eq!(
            warnings("黄枫组 领取地点吗 风筝材料包"),
            ["黄枫组", "领取地点吗"]
        );
        assert_eq!(warnings("黄枫组 风筝材料箱"), ["黄枫组", "风筝材料箱"]);
        assert_eq!(warnings("风筝材料箱 黄枫组"), ["风筝材料箱", "黄枫组"]);
        assert_eq!(warnings("黄枫组 黄枫组 风筝材料包"), ["黄枫组"]);
        assert_eq!(warnings("请问 黄枫组 风筝材料箱"), ["黄枫组", "请问"]);
        assert_eq!(warnings("周五 风筝材料箱 黄枫组"), ["风筝材料箱", "周五"]);
        assert_eq!(
            warnings("黄枫组 风筝材料箱 领取地点吗"),
            ["黄枫组", "风筝材料箱"]
        );
        assert_eq!(warnings("请问 黄枫组呀 风筝材料包"), ["请问"]);
        assert_eq!(warnings("请问 黄枫组 风筝材料包 加急"), ["请问"]);
        assert_eq!(warnings("周六临时通知 黄枫组 风筝材料包"), ["临时通知"]);
        assert_eq!(
            warnings("甲乙丙丁戊己庚辛壬 黄枫组"),
            ["甲乙丙丁戊己庚辛壬", "黄枫组"]
        );
        assert_eq!(
            warnings("甲乙丙丁戊己庚辛壬癸 黄枫组"),
            ["甲乙丙丁戊己庚辛壬癸"]
        );
    }

    #[test]
    fn a_changed_group_item_or_place_precedes_a_missing_two_character_term_in_any_order() {
        for [group, item, place] in [
            [
                ["紫云队", "青云队", "紫云组", "紫杉队"],
                ["速写本", "手写本", "速写板", "速记本"],
                ["白石馆", "青石馆", "白石厅", "白鹭馆"],
            ],
            [
                ["新月组", "明月组", "新月队", "新荷组"],
                ["防水袋", "储水袋", "防水盒", "防潮袋"],
                ["南风台", "西风台", "南风亭", "南山台"],
            ],
            [
                ["飞鸟团", "青鸟团", "飞鸟组", "飞燕团"],
                ["收音机", "录音机", "收音器", "收款机"],
                ["银杏廊", "金杏廊", "银杏厅", "银松廊"],
            ],
        ] {
            let shown = format!(
                "周六，{}在{}领取{}，请带好登记凭证。",
                group[0], place[0], item[0]
            );
            for ([_, variants @ ..], a, b) in [
                (group, item[0], place[0]),
                (item, group[0], place[0]),
                (place, group[0], item[0]),
            ] {
                for changed in variants {
                    for query in [
                        format!("请问 周六 {changed} {a} {b} 领取"),
                        format!("周六 {a} {b} 领取 {changed} 请问"),
                        format!("{changed}　查找　{b}　周六　领取　{a}"),
                        format!("{a} 领取 周六 查找 {b} {changed}"),
                    ] {
                        let words = unmatched_phrases(&query, &shown, &partial_query_terms(&query));
                        assert_eq!(words.first().map(String::as_str), Some(changed), "{query}");
                    }
                }
            }
        }
    }

    #[test]
    fn partial_preview_keeps_focus_on_the_ranked_occurrence() {
        let text = "🌱拼花板的包装已到。银杏组的拼花板送到南园。";
        let terms = partial_query_terms("银杏组的拼花板在哪");
        let start = text.find("银杏组").unwrap();
        let end = text.find("送到").unwrap();
        let ranges = preview_ranges(text, &terms, SourceMatchKind::PartialBody { start, end });
        let part = preview_part(text, ranges[0].clone(), &terms);
        assert_eq!(part.bytes.start, start);
        assert_eq!(part.lines[0].matches.len(), 1);
        assert_eq!(part.lines[0].matches[0], 0..end - start);
    }

    #[test]
    fn clipped_partial_names_keep_context_without_restoring_a_competing_pair() {
        for (prefix, query, retained) in [
            ("风筝材料包已到。🌱周六，青", "黄枫组 风筝材料包", "青"),
            ("风筝材料包青", "黄枫组 风筝材料包", "青"),
            ("风筝材料包，青", "青枫 枫组 风筝材料包", ""),
            ("风筝材料包。白桦", "红桦 枫组 风筝材料包", "白桦"),
        ] {
            let text = format!("{prefix}枫组的风筝材料包");
            let start = prefix.len();
            let terms = partial_query_terms(query);
            let kind = SourceMatchKind::PartialBody {
                start,
                end: text.len(),
            };
            let range = preview_ranges(&text, &terms, kind).remove(0);
            assert_eq!(&text[range.start..start], retained);
            let part = preview_part(&text, range, &terms);
            assert_eq!(part.lines[0].matches[0].start, retained.len());
        }
    }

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
            unmatched_phrases: Vec::new(),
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
