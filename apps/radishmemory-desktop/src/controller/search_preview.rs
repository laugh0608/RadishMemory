//! Byte ranges in the verified, original strings. The worker builds result
//! previews. The reader only needs to scan the currently displayed excerpt.
use super::{EXCERPT_CHARACTERS, SourceSearchResult};
use radishmemory_application::{SourceMatchKind, literal_query_terms};
use std::ops::Range;

#[derive(Clone)]
pub(crate) struct SearchPreview {
    pub title_matches: Vec<Range<usize>>,
    pub body: Range<usize>,
    pub body_matches: Vec<Range<usize>>,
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
            let mut body = window(content, 0);
            let mut body_matches = matches(&content[body.clone()], &terms);
            if body_matches.is_empty()
                && body.end < content.len()
                && hit.match_kind() != SourceMatchKind::Title
            {
                let lower = content.to_ascii_lowercase();
                if let Some(start) = terms.iter().filter_map(|term| lower.find(term)).min() {
                    let context = content[..start]
                        .char_indices()
                        .rev()
                        .nth(31)
                        .map_or(0, |(index, _)| index);
                    body = window(content, context);
                    body_matches = matches(&content[body.clone()], &terms);
                }
            }
            SearchPreview {
                title_matches: matches(title, &terms),
                body,
                body_matches,
            }
        })
        .collect()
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
    fn content_preview_respects_unicode_boundaries() {
        let content = "萝".repeat(401);
        let preview = &content[window(&content, 0)];
        assert_eq!(preview.chars().count(), 400);
        assert_eq!(&content[preview.len()..], "萝");
    }
}
