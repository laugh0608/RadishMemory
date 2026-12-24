#[cfg(test)]
mod eligibility_tests;
mod partial;

use std::collections::{BTreeMap, BTreeSet};

use radishmemory_core::{
    DeletionState, GovernedCanonicalObject, Identifier, LocalSearchHit, LocalSearchRequest,
    MemoryRecord, MemoryState, RetentionMode, Sensitivity, SourceArtifact, SourceFragment,
    Timestamp,
};
use rusqlite::{Connection, params};

use crate::memory_store::load_memory_record_closure_with;
use crate::source_store::{
    SourceLoader, identifier, load_resolved_fragment_with, load_source_artifact, sensitivity_str,
};
use crate::{RecallProfile, SqliteError, SqliteStorageReason};

const SOURCE_FRAGMENT_KIND: &str = "source_fragment";
const MEMORY_RECORD_KIND: &str = "memory_record";

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct RecallKey {
    object_kind: String,
    object_id: String,
}

impl RecallKey {
    fn source(fragment: &SourceFragment) -> Self {
        Self {
            object_kind: SOURCE_FRAGMENT_KIND.to_owned(),
            object_id: fragment.params().fragment_id.as_str().to_owned(),
        }
    }

    fn memory(record: &MemoryRecord) -> Self {
        Self {
            object_kind: MEMORY_RECORD_KIND.to_owned(),
            object_id: record.params().memory_id.as_str().to_owned(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct RecallRow {
    namespace_id: String,
    sensitivity: String,
    content: String,
    title_terms: Option<(String, String)>,
}

impl RecallRow {
    fn source(fragment: &SourceFragment, source: &SourceArtifact, profile: RecallProfile) -> Self {
        let fragment = fragment.params();
        Self {
            namespace_id: fragment.namespace_id.as_str().to_owned(),
            sensitivity: sensitivity_str(fragment.governance.sensitivity()).to_owned(),
            content: fragment.content.as_str().to_owned(),
            title_terms: (profile == RecallProfile::HanPhraseV2).then(|| {
                let title = source
                    .params()
                    .title
                    .as_ref()
                    .map_or("", |title| title.as_str());
                crate::recall_codec::fields(title)
            }),
        }
    }

    fn memory(record: &MemoryRecord, profile: RecallProfile) -> Self {
        let value = record.params();
        Self {
            namespace_id: value.namespace_id.as_str().to_owned(),
            sensitivity: sensitivity_str(value.governance.sensitivity()).to_owned(),
            content: value.content.text().as_str().to_owned(),
            title_terms: (profile == RecallProfile::HanPhraseV2).then(Default::default),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ProjectionRow {
    namespace_id: String,
    current_state: String,
    last_state_event_id: String,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct SourceLineageKey {
    namespace_id: String,
    lineage_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SourceTipRow {
    source_id: String,
    version: i64,
}

#[derive(Clone)]
struct Candidate {
    hit: LocalSearchHit,
    title: Option<radishmemory_core::NonEmptyText>,
    namespace_id: Identifier,
    sensitivity: Sensitivity,
    available_at: Timestamp,
    retention_mode: RetentionMode,
    retention_expires_at: Option<Timestamp>,
}

impl Candidate {
    fn source(fragment: SourceFragment, source: &SourceArtifact, keep_title: bool) -> Self {
        let governance = fragment.governance();
        Self {
            namespace_id: fragment.params().namespace_id.clone(),
            sensitivity: governance.sensitivity(),
            available_at: source.params().captured_at.clone(),
            retention_mode: governance.retention().mode(),
            retention_expires_at: governance.retention().expires_at().cloned(),
            hit: LocalSearchHit::SourceFragment(Box::new(fragment)),
            title: if keep_title {
                source.params().title.clone()
            } else {
                None
            },
        }
    }

    fn memory(record: MemoryRecord) -> Self {
        let value = record.params();
        let governance = &value.governance;
        Self {
            namespace_id: value.namespace_id.clone(),
            sensitivity: governance.sensitivity(),
            available_at: value.created_at.clone(),
            retention_mode: governance.retention().mode(),
            retention_expires_at: governance.retention().expires_at().cloned(),
            hit: LocalSearchHit::MemoryRecord(Box::new(record)),
            title: None,
        }
    }

    fn is_eligible(&self, request: &LocalSearchRequest) -> bool {
        if &self.namespace_id != request.namespace_id()
            || !request.allows_sensitivity(self.sensitivity)
            || self.available_at > *request.as_of()
        {
            return false;
        }
        if self.retention_mode == RetentionMode::UntilTime
            && self
                .retention_expires_at
                .as_ref()
                .is_none_or(|expires_at| expires_at <= request.as_of())
        {
            return false;
        }
        match &self.hit {
            LocalSearchHit::SourceFragment(_) => true,
            LocalSearchHit::MemoryRecord(record) => {
                record.params().valid_time.contains(request.as_of())
            }
        }
    }
}

#[derive(Default)]
struct Catalog {
    recall_rows: BTreeMap<RecallKey, RecallRow>,
    projections: BTreeMap<String, ProjectionRow>,
    candidates: BTreeMap<RecallKey, Candidate>,
}

impl Catalog {
    fn load(connection: &Connection) -> Result<Self, SqliteError> {
        Self::load_with(connection, &load_source_artifact, None)
    }

    fn load_with(
        connection: &Connection,
        load_source: SourceLoader<'_>,
        request: Option<&LocalSearchRequest>,
    ) -> Result<Self, SqliteError> {
        let _cost = crate::read_cost::span(crate::read_cost::Stage::CatalogLoad);
        verify_source_tips(connection, load_source)?;
        let profile = crate::recall_profile::read(connection)?;
        let mut catalog = Self::default();
        catalog.load_sources(connection, load_source, request, profile)?;
        catalog.load_memories(
            connection,
            load_source,
            request.is_some_and(LocalSearchRequest::includes_memories),
            profile,
        )?;
        Ok(catalog)
    }

    fn load_sources(
        &mut self,
        connection: &Connection,
        load_source: SourceLoader<'_>,
        request: Option<&LocalSearchRequest>,
        profile: RecallProfile,
    ) -> Result<(), SqliteError> {
        let mut statement = connection
            .prepare(
                "SELECT f.namespace_id, f.fragment_id
                 FROM radishmemory_source_fragments AS f
                 JOIN radishmemory_source_artifacts AS a ON a.source_id = f.source_id
                 JOIN radishmemory_source_lineage_tips AS tip
                   ON tip.namespace_id = a.namespace_id
                  AND tip.lineage_id = a.lineage_id
                  AND tip.source_id = a.source_id
                  AND tip.version = a.version
                 WHERE f.deletion_state = 'active' AND a.deletion_state = 'active'
                 ORDER BY f.namespace_id, f.fragment_id",
            )
            .map_err(SqliteError::storage)?;
        let stored = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(SqliteError::storage)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(SqliteError::storage)?;
        drop(statement);

        for (namespace, fragment_id) in stored {
            let namespace = identifier(namespace)?;
            let fragment_id = identifier(fragment_id)?;
            let (fragment, source) =
                load_resolved_fragment_with(connection, &namespace, &fragment_id, load_source)?
                    .ok_or_else(derived_mismatch)?;
            if fragment.governance().deletion_state() != DeletionState::Active
                || source.governance().deletion_state() != DeletionState::Active
            {
                continue;
            }
            let key = RecallKey::source(&fragment);
            let row = RecallRow::source(&fragment, &source, profile);
            insert_unique(&mut self.recall_rows, key.clone(), row)?;
            if let Some(request) = request.filter(|request| request.includes_source(&source)) {
                let keep_title = profile == RecallProfile::HanPhraseV2
                    && request.source_mode() == radishmemory_core::SourceSearchMode::PartialIfEmpty;
                insert_unique(
                    &mut self.candidates,
                    key,
                    Candidate::source(fragment, &source, keep_title),
                )?;
            }
        }
        Ok(())
    }

    fn load_memories(
        &mut self,
        connection: &Connection,
        load_source: SourceLoader<'_>,
        include_candidates: bool,
        profile: RecallProfile,
    ) -> Result<(), SqliteError> {
        let mut statement = connection
            .prepare(
                "SELECT namespace_id, memory_id
                 FROM radishmemory_memory_records
                 WHERE deletion_state = 'active'
                 ORDER BY namespace_id, memory_id",
            )
            .map_err(SqliteError::storage)?;
        let stored = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(SqliteError::storage)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(SqliteError::storage)?;
        drop(statement);

        for (namespace, memory_id) in stored {
            let namespace = identifier(namespace)?;
            let memory_id = identifier(memory_id)?;
            let (record, _) =
                load_memory_record_closure_with(connection, &namespace, &memory_id, load_source)?
                    .ok_or_else(derived_mismatch)?;
            let value = record.params();
            insert_unique(
                &mut self.projections,
                value.memory_id.as_str().to_owned(),
                ProjectionRow {
                    namespace_id: value.namespace_id.as_str().to_owned(),
                    current_state: memory_state_str(value.current_state).to_owned(),
                    last_state_event_id: value.last_state_event_id.as_str().to_owned(),
                },
            )?;
            if value.current_state != MemoryState::Confirmed
                || record.governance().deletion_state() != DeletionState::Active
            {
                continue;
            }
            let key = RecallKey::memory(&record);
            let row = RecallRow::memory(&record, profile);
            insert_unique(&mut self.recall_rows, key.clone(), row)?;
            if include_candidates {
                insert_unique(&mut self.candidates, key, Candidate::memory(record))?;
            }
        }
        Ok(())
    }
}

pub(crate) fn rebuild(connection: &Connection) -> Result<(), SqliteError> {
    rebuild_with_sources(connection, &load_source_artifact)
}

pub(crate) fn rebuild_with_sources(
    connection: &Connection,
    load_source: SourceLoader<'_>,
) -> Result<(), SqliteError> {
    let source_tips = expected_source_tips_with(connection, load_source)?;
    connection
        .execute("DELETE FROM radishmemory_source_lineage_tips", [])
        .map_err(SqliteError::storage)?;
    for (key, row) in &source_tips {
        connection
            .execute(
                "INSERT INTO radishmemory_source_lineage_tips (
                     namespace_id, lineage_id, source_id, version
                 ) VALUES (?1, ?2, ?3, ?4)",
                params![key.namespace_id, key.lineage_id, row.source_id, row.version,],
            )
            .map_err(SqliteError::storage)?;
    }
    let expected = Catalog::load_with(connection, load_source, None)?;
    connection
        .execute("DELETE FROM radishmemory_recall_fts", [])
        .map_err(SqliteError::storage)?;
    connection
        .execute("DELETE FROM radishmemory_memory_current_projection", [])
        .map_err(SqliteError::storage)?;
    for (memory_id, row) in &expected.projections {
        connection
            .execute(
                "INSERT INTO radishmemory_memory_current_projection (
                     memory_id, namespace_id, current_state, last_state_event_id
                 ) VALUES (?1, ?2, ?3, ?4)",
                params![
                    memory_id,
                    row.namespace_id,
                    row.current_state,
                    row.last_state_event_id,
                ],
            )
            .map_err(SqliteError::storage)?;
    }
    let profile = crate::recall_profile::read(connection)?;
    for (key, row) in &expected.recall_rows {
        insert_recall_row(connection, key, row, profile)?;
    }
    verify_catalog(connection, &expected)
}

pub(crate) fn verify(connection: &Connection) -> Result<(), SqliteError> {
    let expected = Catalog::load(connection)?;
    verify_catalog(connection, &expected)
}

/// Check the canonical inputs that produce tips and memory projections without
/// using their persisted derivations. Managed source fragments are checked separately.
pub(crate) fn verify_rebuild_inputs(connection: &Connection) -> Result<(), SqliteError> {
    expected_source_tips_with(connection, &load_source_artifact)?;
    Catalog::default().load_memories(
        connection,
        &load_source_artifact,
        false,
        RecallProfile::LegacyUnicode61,
    )
}

pub(crate) fn verify_with_sources(
    connection: &Connection,
    load_source: SourceLoader<'_>,
) -> Result<(), SqliteError> {
    verify_catalog(
        connection,
        &Catalog::load_with(connection, load_source, None)?,
    )
}

fn verify_source_tips(
    connection: &Connection,
    load_source: SourceLoader<'_>,
) -> Result<(), SqliteError> {
    if expected_source_tips_with(connection, load_source)? != actual_source_tips(connection)? {
        return Err(derived_mismatch());
    }
    Ok(())
}

fn expected_source_tips_with(
    connection: &Connection,
    load_source: SourceLoader<'_>,
) -> Result<BTreeMap<SourceLineageKey, SourceTipRow>, SqliteError> {
    let mut statement = connection
        .prepare(
            "SELECT source.namespace_id, source.lineage_id, source.source_id, source.version
             FROM radishmemory_source_artifacts AS source
             WHERE source.deletion_state = 'active'
               AND NOT EXISTS (
                   SELECT 1
                   FROM radishmemory_source_artifacts AS newer
                   WHERE newer.namespace_id = source.namespace_id
                     AND newer.lineage_id = source.lineage_id
                     AND newer.version > source.version
               )
             ORDER BY source.namespace_id, source.lineage_id",
        )
        .map_err(SqliteError::storage)?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                SourceLineageKey {
                    namespace_id: row.get(0)?,
                    lineage_id: row.get(1)?,
                },
                SourceTipRow {
                    source_id: row.get(2)?,
                    version: row.get(3)?,
                },
            ))
        })
        .map_err(SqliteError::storage)?;
    let tips = collect_unique(rows)?;
    for (key, tip) in &tips {
        if tip.version <= 0 {
            return Err(derived_mismatch());
        }
        let namespace_id = identifier(key.namespace_id.clone())?;
        let source_id = identifier(tip.source_id.clone())?;
        let source =
            load_source(connection, &namespace_id, &source_id)?.ok_or_else(derived_mismatch)?;
        if source.params().lineage_id.as_str() != key.lineage_id
            || i64::try_from(source.params().version.get()) != Ok(tip.version)
        {
            return Err(derived_mismatch());
        }
    }
    Ok(tips)
}

fn actual_source_tips(
    connection: &Connection,
) -> Result<BTreeMap<SourceLineageKey, SourceTipRow>, SqliteError> {
    let mut statement = connection
        .prepare(
            "SELECT namespace_id, lineage_id, source_id, version
             FROM radishmemory_source_lineage_tips
             ORDER BY namespace_id, lineage_id",
        )
        .map_err(SqliteError::storage)?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                SourceLineageKey {
                    namespace_id: row.get(0)?,
                    lineage_id: row.get(1)?,
                },
                SourceTipRow {
                    source_id: row.get(2)?,
                    version: row.get(3)?,
                },
            ))
        })
        .map_err(SqliteError::storage)?;
    collect_unique(rows)
}

pub(crate) fn search(
    connection: &Connection,
    request: &LocalSearchRequest,
) -> Result<Vec<LocalSearchHit>, SqliteError> {
    search_with_sources(connection, request, &load_source_artifact)
}

pub(crate) fn search_with_sources(
    connection: &Connection,
    request: &LocalSearchRequest,
    load_source: SourceLoader<'_>,
) -> Result<Vec<LocalSearchHit>, SqliteError> {
    Ok(search_matches(connection, request, load_source, false)?
        .into_iter()
        .map(|(hit, _)| hit)
        .collect())
}

/// Describes the first tier that matched a source. Only Body is sufficient
/// evidence for a local answer, even if a combined hit contains some terms.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceMatchKind {
    Body,
    Title,
    TitleAndBody,
    /// Best matching window, in UTF-8 bytes relative to the verified fragment.
    PartialBody {
        start: usize,
        end: usize,
    },
    PartialTitle,
}

impl SourceMatchKind {
    #[must_use]
    pub const fn is_partial(self) -> bool {
        matches!(self, Self::PartialBody { .. } | Self::PartialTitle)
    }
}

pub struct SourceSearchMatch {
    pub fragment: Box<SourceFragment>,
    pub match_kind: SourceMatchKind,
}

pub(crate) fn search_source_matches(
    connection: &Connection,
    request: &LocalSearchRequest,
    load_source: SourceLoader<'_>,
) -> Result<Vec<SourceSearchMatch>, SqliteError> {
    if request.includes_memories() {
        return Err(SqliteError::search(rusqlite::Error::InvalidQuery));
    }
    search_matches(connection, request, load_source, true)?
        .into_iter()
        .map(|(hit, match_kind)| match hit {
            LocalSearchHit::SourceFragment(fragment) => Ok(SourceSearchMatch {
                fragment,
                match_kind,
            }),
            LocalSearchHit::MemoryRecord(_) => Err(derived_mismatch()),
        })
        .collect()
}

fn search_matches(
    connection: &Connection,
    request: &LocalSearchRequest,
    load_source: SourceLoader<'_>,
    source_search: bool,
) -> Result<Vec<(LocalSearchHit, SourceMatchKind)>, SqliteError> {
    let catalog = Catalog::load_with(connection, load_source, Some(request))?;
    verify_catalog(connection, &catalog)?;
    let preparation_cost = crate::read_cost::span(crate::read_cost::Stage::QueryPreparation);
    let profile = crate::recall_profile::read(connection)?;
    let expressions = match profile {
        RecallProfile::LegacyUnicode61 => crate::recall_codec::Expressions {
            han_only: false,
            body: fts_expression(request.query().as_str()),
            title: None,
            combined: None,
        },
        RecallProfile::HanPhraseV1 | RecallProfile::HanPhraseV2 => {
            let Some(expressions) = crate::recall_codec::expressions(
                request.query().as_str(),
                source_search && profile == RecallProfile::HanPhraseV2,
            )?
            else {
                return Ok(Vec::new());
            };
            expressions
        }
    };
    let eligible = catalog
        .candidates
        .iter()
        .filter(|(_, candidate)| candidate.is_eligible(request))
        .map(|(key, _)| key.clone())
        .collect::<BTreeSet<_>>();
    if eligible.is_empty() {
        return Ok(Vec::new());
    }
    populate_search_eligibility(connection, &eligible)?;
    drop(preparation_cost);
    let match_cost = crate::read_cost::span(crate::read_cost::Stage::FtsMatch);
    let query_result = (|| {
        let limit = request.top_k();
        let mut hits = Vec::with_capacity(limit.min(eligible.len()));
        for key in matching_keys(connection, &expressions.body)?
            .into_iter()
            .take(limit)
        {
            let candidate = catalog.candidates.get(&key).ok_or_else(derived_mismatch)?;
            hits.push((candidate.hit.clone(), SourceMatchKind::Body));
        }
        if !source_search || hits.len() == limit {
            return Ok(hits);
        }
        let mut seen_sources = BTreeSet::new();
        for (hit, _) in &hits {
            let LocalSearchHit::SourceFragment(fragment) = hit else {
                return Err(derived_mismatch());
            };
            seen_sources.insert(fragment.params().source_id.clone());
        }
        // Preserve both earlier rankings. A union-of-columns query also matches
        // the higher tiers, so exclude their sources before filling remaining slots.
        for (expression, kind) in [
            (expressions.title, SourceMatchKind::Title),
            (expressions.combined, SourceMatchKind::TitleAndBody),
        ] {
            let Some(expression) = expression else {
                continue;
            };
            for key in matching_keys(connection, &expression)? {
                let candidate = catalog.candidates.get(&key).ok_or_else(derived_mismatch)?;
                let LocalSearchHit::SourceFragment(fragment) = &candidate.hit else {
                    return Err(derived_mismatch());
                };
                if seen_sources.insert(fragment.params().source_id.clone()) {
                    hits.push((candidate.hit.clone(), kind));
                }
                if hits.len() == limit {
                    return Ok(hits);
                }
            }
        }
        if hits.is_empty()
            && expressions.han_only
            && request.source_mode() == radishmemory_core::SourceSearchMode::PartialIfEmpty
        {
            return partial::search(connection, request, &catalog, profile);
        }
        Ok(hits)
    })();
    let cleanup_result = connection
        .execute("DELETE FROM temp.radishmemory_search_eligible", [])
        .map_err(SqliteError::search);
    let hits = query_result?;
    cleanup_result?;
    drop(match_cost);
    Ok(hits)
}

fn matching_keys(connection: &Connection, expression: &str) -> Result<Vec<RecallKey>, SqliteError> {
    #[cfg(test)]
    eligibility_tests::record_eligibility(connection);
    let mut statement = connection
        .prepare(
            "SELECT recall.object_kind, recall.object_id
             FROM radishmemory_recall_fts AS recall
             INNER JOIN temp.radishmemory_search_eligible AS eligible
                 ON eligible.object_kind = recall.object_kind
                AND eligible.object_id = recall.object_id
             WHERE radishmemory_recall_fts MATCH ?1
             ORDER BY bm25(radishmemory_recall_fts), recall.object_kind, recall.object_id",
        )
        .map_err(SqliteError::search)?;
    let keys = statement
        .query_map([expression], |row| {
            Ok(RecallKey {
                object_kind: row.get(0)?,
                object_id: row.get(1)?,
            })
        })
        .map_err(SqliteError::search)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(SqliteError::search)?;
    #[cfg(test)]
    eligibility_tests::record_matches(&keys);
    Ok(keys)
}

fn populate_search_eligibility(
    connection: &Connection,
    eligible: &BTreeSet<RecallKey>,
) -> Result<(), SqliteError> {
    connection
        .execute_batch(
            "CREATE TEMP TABLE IF NOT EXISTS radishmemory_search_eligible (
                 object_kind TEXT NOT NULL,
                 object_id TEXT NOT NULL,
                 PRIMARY KEY (object_kind, object_id)
             ) WITHOUT ROWID;
             DELETE FROM temp.radishmemory_search_eligible;",
        )
        .map_err(SqliteError::search)?;
    for key in eligible {
        let changed = connection
            .execute(
                "INSERT INTO temp.radishmemory_search_eligible (object_kind, object_id)
                 VALUES (?1, ?2)",
                params![key.object_kind, key.object_id],
            )
            .map_err(SqliteError::search)?;
        if changed != 1 {
            return Err(derived_mismatch());
        }
    }
    Ok(())
}

pub(crate) fn insert_source_fragment(
    connection: &Connection,
    fragment: &SourceFragment,
    source: &SourceArtifact,
) -> Result<(), SqliteError> {
    if fragment.governance().deletion_state() != DeletionState::Active
        || source.governance().deletion_state() != DeletionState::Active
    {
        return Ok(());
    }
    let is_tip: bool = connection
        .query_row(
            "SELECT EXISTS (
                 SELECT 1 FROM radishmemory_source_lineage_tips
                 WHERE namespace_id = ?1 AND lineage_id = ?2
                   AND source_id = ?3 AND version = ?4
             )",
            params![
                source.params().namespace_id.as_str(),
                source.params().lineage_id.as_str(),
                source.params().source_id.as_str(),
                i64::try_from(source.params().version.get()).map_err(|_| derived_mismatch())?,
            ],
            |row| row.get(0),
        )
        .map_err(SqliteError::storage)?;
    if !is_tip {
        return Ok(());
    }
    let key = RecallKey::source(fragment);
    require_recall_row_absent(connection, &key)?;
    let profile = crate::recall_profile::read(connection)?;
    insert_recall_row(
        connection,
        &key,
        &RecallRow::source(fragment, source, profile),
        profile,
    )
}

pub(crate) fn remove_source_fragments(
    connection: &Connection,
    source_id: &Identifier,
) -> Result<usize, SqliteError> {
    connection
        .execute(
            "DELETE FROM radishmemory_recall_fts
             WHERE object_kind = ?1
               AND object_id IN (
                   SELECT fragment_id FROM radishmemory_source_fragments WHERE source_id = ?2
               )",
            params![SOURCE_FRAGMENT_KIND, source_id.as_str()],
        )
        .map_err(SqliteError::storage)
}

pub(crate) fn insert_memory_record(
    connection: &Connection,
    record: &MemoryRecord,
) -> Result<(), SqliteError> {
    let value = record.params();
    let changed = connection
        .execute(
            "INSERT INTO radishmemory_memory_current_projection (
                 memory_id, namespace_id, current_state, last_state_event_id
             ) VALUES (?1, ?2, ?3, ?4)",
            params![
                value.memory_id.as_str(),
                value.namespace_id.as_str(),
                memory_state_str(value.current_state),
                value.last_state_event_id.as_str(),
            ],
        )
        .map_err(SqliteError::storage)?;
    if changed != 1 {
        return Err(derived_mismatch());
    }
    if value.current_state == MemoryState::Confirmed
        && record.governance().deletion_state() == DeletionState::Active
    {
        let key = RecallKey::memory(record);
        require_recall_row_absent(connection, &key)?;
        let profile = crate::recall_profile::read(connection)?;
        insert_recall_row(
            connection,
            &key,
            &RecallRow::memory(record, profile),
            profile,
        )?;
    }
    Ok(())
}

pub(crate) fn update_memory_record(
    connection: &Connection,
    record: &MemoryRecord,
) -> Result<(), SqliteError> {
    let value = record.params();
    let changed = connection
        .execute(
            "UPDATE radishmemory_memory_current_projection
             SET current_state = ?1, last_state_event_id = ?2
             WHERE memory_id = ?3 AND namespace_id = ?4 AND current_state = 'confirmed'",
            params![
                memory_state_str(value.current_state),
                value.last_state_event_id.as_str(),
                value.memory_id.as_str(),
                value.namespace_id.as_str(),
            ],
        )
        .map_err(SqliteError::storage)?;
    if changed != 1 {
        return Err(derived_mismatch());
    }
    let key = RecallKey::memory(record);
    let removed = connection
        .execute(
            "DELETE FROM radishmemory_recall_fts
             WHERE object_kind = ?1 AND object_id = ?2",
            params![key.object_kind, key.object_id],
        )
        .map_err(SqliteError::storage)?;
    if removed != 1 {
        return Err(derived_mismatch());
    }
    Ok(())
}

fn verify_catalog(connection: &Connection, expected: &Catalog) -> Result<(), SqliteError> {
    let _cost = crate::read_cost::span(crate::read_cost::Stage::DerivedValidation);
    let profile = crate::recall_profile::read(connection)?;
    let actual_projections = load_actual_projections(connection)?;
    let actual_recall_rows = load_actual_recall_rows(connection, profile)?;
    if actual_projections != expected.projections || actual_recall_rows != expected.recall_rows {
        return Err(derived_mismatch());
    }
    if profile != RecallProfile::LegacyUnicode61 {
        crate::recall_profile::verify_index(connection)?;
    }
    Ok(())
}

fn load_actual_projections(
    connection: &Connection,
) -> Result<BTreeMap<String, ProjectionRow>, SqliteError> {
    let mut statement = connection
        .prepare(
            "SELECT memory_id, namespace_id, current_state, last_state_event_id
             FROM radishmemory_memory_current_projection
             ORDER BY memory_id",
        )
        .map_err(SqliteError::storage)?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                ProjectionRow {
                    namespace_id: row.get(1)?,
                    current_state: row.get(2)?,
                    last_state_event_id: row.get(3)?,
                },
            ))
        })
        .map_err(SqliteError::storage)?;
    collect_unique(rows)
}

fn load_actual_recall_rows(
    connection: &Connection,
    profile: RecallProfile,
) -> Result<BTreeMap<RecallKey, RecallRow>, SqliteError> {
    if profile != RecallProfile::LegacyUnicode61 {
        let mut statement = connection
            .prepare("SELECT content, han_terms, word_terms FROM radishmemory_recall_fts")
            .map_err(SqliteError::storage)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })
            .map_err(SqliteError::storage)?;
        for row in rows {
            let (content, han, words) = row.map_err(SqliteError::storage)?;
            if crate::recall_codec::fields(&content) != (han, words) {
                return Err(derived_mismatch());
            }
        }
    }
    let sql = if profile == RecallProfile::HanPhraseV2 {
        "SELECT object_kind, object_id, namespace_id, sensitivity, content, title_han_terms, title_word_terms
             FROM radishmemory_recall_fts
             ORDER BY object_kind, object_id"
    } else {
        "SELECT object_kind, object_id, namespace_id, sensitivity, content, NULL, NULL
             FROM radishmemory_recall_fts
             ORDER BY object_kind, object_id"
    };
    let mut statement = connection.prepare(sql).map_err(SqliteError::storage)?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                RecallKey {
                    object_kind: row.get(0)?,
                    object_id: row.get(1)?,
                },
                RecallRow {
                    namespace_id: row.get(2)?,
                    sensitivity: row.get(3)?,
                    content: row.get(4)?,
                    title_terms: row.get::<_, Option<String>>(5)?.zip(row.get(6)?),
                },
            ))
        })
        .map_err(SqliteError::storage)?;
    collect_unique(rows)
}

fn collect_unique<K, V>(
    rows: impl Iterator<Item = rusqlite::Result<(K, V)>>,
) -> Result<BTreeMap<K, V>, SqliteError>
where
    K: Ord,
{
    let mut values = BTreeMap::new();
    for row in rows {
        let (key, value) = row.map_err(SqliteError::storage)?;
        insert_unique(&mut values, key, value)?;
    }
    Ok(values)
}

fn insert_unique<K, V>(values: &mut BTreeMap<K, V>, key: K, value: V) -> Result<(), SqliteError>
where
    K: Ord,
{
    if values.insert(key, value).is_some() {
        return Err(derived_mismatch());
    }
    Ok(())
}

fn insert_recall_row(
    connection: &Connection,
    key: &RecallKey,
    row: &RecallRow,
    profile: RecallProfile,
) -> Result<(), SqliteError> {
    let changed = match profile {
        RecallProfile::LegacyUnicode61 => connection.execute(
            "INSERT INTO radishmemory_recall_fts (object_kind, object_id, namespace_id, sensitivity, content) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![key.object_kind, key.object_id, row.namespace_id, row.sensitivity, row.content],
        ),
        RecallProfile::HanPhraseV1 => {
            let (han, words) = crate::recall_codec::fields(&row.content);
            connection.execute(
                "INSERT INTO radishmemory_recall_fts (object_kind, object_id, namespace_id, sensitivity, content, han_terms, word_terms) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![key.object_kind, key.object_id, row.namespace_id, row.sensitivity, row.content, han, words],
            )
        }
        RecallProfile::HanPhraseV2 => {
            let (han, words) = crate::recall_codec::fields(&row.content);
            let (title_han, title_words) = row.title_terms.as_ref().ok_or_else(derived_mismatch)?;
            connection.execute(
                "INSERT INTO radishmemory_recall_fts (object_kind, object_id, namespace_id, sensitivity, content, han_terms, word_terms, title_han_terms, title_word_terms) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![key.object_kind, key.object_id, row.namespace_id, row.sensitivity, row.content, han, words, title_han, title_words],
            )
        }
    }.map_err(SqliteError::storage)?;
    if changed != 1 {
        return Err(derived_mismatch());
    }
    Ok(())
}

fn require_recall_row_absent(connection: &Connection, key: &RecallKey) -> Result<(), SqliteError> {
    let count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM radishmemory_recall_fts
             WHERE object_kind = ?1 AND object_id = ?2",
            params![key.object_kind, key.object_id],
            |row| row.get(0),
        )
        .map_err(SqliteError::storage)?;
    if count != 0 {
        return Err(derived_mismatch());
    }
    Ok(())
}

fn fts_expression(query: &str) -> String {
    query
        .split_whitespace()
        .map(|term| format!("\"{}\"", term.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(" ")
}

fn memory_state_str(value: MemoryState) -> &'static str {
    match value {
        MemoryState::Confirmed => "confirmed",
        MemoryState::Superseded => "superseded",
        MemoryState::Contradicted => "contradicted",
        MemoryState::Retracted => "retracted",
        MemoryState::Expired => "expired",
    }
}

fn derived_mismatch() -> SqliteError {
    SqliteError::invalid_stored(SqliteStorageReason::DerivedDataMismatch)
}
