use crate::controller::{PreviewLine, text_excerpt};
use radishmemory_application::{Citation, Identifier, NonEmptyText, SourceCitationEvidence};

pub(crate) struct ComparisonSelection {
    pub citation: Citation,
    // A pinned historical version can outlive several different search hits.
    pub last_current_source: Identifier,
    pub start: usize,
    // Keep only offsets. Even the lead-in must come from revalidated evidence.
    pub partial_line: Option<PreviewLine>,
}

#[derive(Clone)]
pub(crate) struct ComparisonCard {
    pub fragment_id: Identifier,
    pub excerpt: Option<ComparisonExcerpt>,
}

#[derive(Clone)]
pub(crate) struct ComparisonExcerpt {
    pub title: Option<NonEmptyText>,
    pub version: u64,
    pub historical: bool,
    pub byte_start: u64,
    pub byte_end: u64,
    pub text: String,
    pub context: Option<ComparisonContext>,
}

#[derive(Clone)]
pub(crate) struct ComparisonContext {
    pub prefix: String,
    pub matches: Vec<std::ops::Range<usize>>,
    pub before: bool,
    pub after: bool,
}

impl ComparisonSelection {
    pub fn card(&self, evidence: Option<&SourceCitationEvidence>) -> ComparisonCard {
        let excerpt = evidence.map(|evidence| {
            let result = &evidence.result;
            // Share the 400-character budget without moving the citation.
            let from = self
                .partial_line
                .as_ref()
                .map_or(self.start, |line| line.bytes.start);
            let (shown, before, after) = text_excerpt(result.content().as_str(), from);
            let (prefix, text) = shown.split_at(self.start - from);
            let context = self.partial_line.as_ref().map(|line| ComparisonContext {
                prefix: prefix.to_owned(),
                matches: line.matches.clone(),
                before: before.is_some(),
                after: after.is_some(),
            });
            let byte_start = result.byte_start() + self.start as u64;
            ComparisonExcerpt {
                title: result.title().cloned(),
                version: result.version().get(),
                historical: self.citation.source_id() != &self.last_current_source,
                byte_start,
                byte_end: byte_start + text.len() as u64,
                text: text.to_owned(),
                context,
            }
        });
        ComparisonCard {
            fragment_id: self.citation.fragment_id().clone(),
            excerpt,
        }
    }
}
