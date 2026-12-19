//! Production application boundary for the Phase 1 local library host.
//!
//! This crate composes the canonical core, the explicit local-file boundary,
//! the SQLite adapter, and explicit encrypted-library coordination. It does not own
//! a desktop toolkit, platform picker,
//! persistent bookmark, network listener, model, or synchronization runtime.

mod capture;
mod encrypted;
mod error;
mod read;

use std::error::Error;
use std::fmt;
use std::path::Path;

use radishmemory_core::{
    ActorRef, ActorType, ComponentStatus, DeleteRequestParams, DeletionEvidenceParams,
    DeletionState, DeletionStore, EgressPolicy, EvidenceRef, EvidenceType, Governance,
    LocalDeletionExecution, ProducerRef, ProducerType, RequestedGuarantee, RetentionMode,
    RetentionRule, SourceCaptureStore, SourceCatalog, SourceFragment, SourceLineageState,
    SourceVault, Version, build_local_purge_targets,
};
pub use radishmemory_core::{
    Citation, DeleteRequest, DeletionEvidence, DeletionOverallStatus, Identifier, MediaType,
    NonEmptyText, Sensitivity, SourceArtifact, SourceCapture, SourceLineageSummary,
    SourceSearchMode, SourceVersionSummary, Timestamp,
};
pub use radishmemory_file_entry::{
    FileCaptureOutcome, FileCaptureReceipt, FileExportReceipt, FileExportRequest, FileReadRequest,
};
use radishmemory_sqlite::SqliteDatabase;

pub use capture::{NoteFormat, is_note_producer, note_body_is_valid};
pub use encrypted::{EncryptedLibrary, EncryptedLibraryLocation};
pub use error::{
    ApplicationError, ApplicationErrorCode, ApplicationErrorReason, ApplicationOperation,
};
pub use radishmemory_sqlite::{
    LibraryFormat, RecallProfile, SourceMatchKind, literal_query_terms, partial_query_terms,
};
pub use read::{SOURCE_COMPARISON_LIMIT, SourceCitationEvidence};
pub use read::{SourceEntry, SourceSavedWithin, SourceSearchFilters};

pub const LOCAL_LIBRARY_HOST_CONTRACT_ID: &str = "radishmemory.phase1-local-library-host/1";

/// Inspect the selected database without opening a library or accessing keys.
pub fn inspect_library_format(
    path: &Path,
    config: &LocalLibraryConfig,
) -> Result<LibraryFormat, ApplicationError> {
    radishmemory_sqlite::inspect_library_format(
        path,
        config.namespace_id.as_str(),
        config.deletion.device_id.as_str(),
        radishmemory_source_vault::PROVIDER_PROFILE,
    )
    .map_err(|source| ApplicationError::storage(ApplicationOperation::OpenLibrary, source))
}

/// Identifier roles requested from the production host runtime.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ApplicationIdentifierKind {
    Namespace,
    Device,
    OriginBinding,
    Source,
    Lineage,
    Fragment,
    DeleteRequest,
    DeletionEvidence,
}

/// Host-owned nondeterministic capabilities, replaceable by deterministic tests.
pub trait ApplicationRuntime {
    type Error: Error + Send + Sync + 'static;

    fn next_identifier(
        &mut self,
        kind: ApplicationIdentifierKind,
    ) -> Result<Identifier, Self::Error>;

    fn now(&mut self) -> Result<Timestamp, Self::Error>;
}

/// Stable local-library defaults supplied once by the trusted desktop host.
#[derive(Clone)]
pub struct LocalLibraryConfig {
    namespace_id: Identifier,
    governance: Governance,
    source_producer: ProducerRef,
    segmenter: ProducerRef,
    deletion: LocalDeletionConfig,
}

/// Trusted local identity and policy inputs for canonical deletion evidence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocalDeletionConfig {
    requested_by: ActorRef,
    authorization_basis: NonEmptyText,
    device_id: Identifier,
    reason_code: NonEmptyText,
    retention_policy_basis: Identifier,
    verified_by: ProducerRef,
}

impl LocalDeletionConfig {
    #[must_use]
    pub const fn new(
        requested_by: ActorRef,
        authorization_basis: NonEmptyText,
        device_id: Identifier,
        reason_code: NonEmptyText,
        retention_policy_basis: Identifier,
        verified_by: ProducerRef,
    ) -> Self {
        Self {
            requested_by,
            authorization_basis,
            device_id,
            reason_code,
            retention_policy_basis,
            verified_by,
        }
    }
}

impl LocalLibraryConfig {
    /// Builds the frozen single-user, single-device Phase 1 local policy profile.
    pub fn phase1_local(
        namespace_id: Identifier,
        device_id: Identifier,
    ) -> Result<Self, ApplicationError> {
        let operation = ApplicationOperation::OpenLibrary;
        let text = |value: &'static str| {
            NonEmptyText::new(value)
                .map_err(|source| ApplicationError::canonical(operation, source))
        };
        let id = |value: &'static str| {
            Identifier::new(value).map_err(|source| ApplicationError::canonical(operation, source))
        };
        let governance = Governance::new(
            Sensitivity::Personal,
            EgressPolicy::LocalOnly,
            RetentionRule::new(RetentionMode::UntilDeleted, None, None)
                .map_err(|source| ApplicationError::canonical(operation, source))?,
            DeletionState::Active,
            id("policy-phase1-local")?,
        )
        .map_err(|source| ApplicationError::canonical(operation, source))?;
        Self::new(
            namespace_id,
            governance,
            ProducerRef::new(
                ProducerType::System,
                id("producer-phase1-desktop")?,
                text("1.0.0")?,
            ),
            ProducerRef::new(
                ProducerType::Rule,
                id("segmenter-whole-file")?,
                text("1.0.0")?,
            ),
            LocalDeletionConfig::new(
                ActorRef::new(ActorType::User, id("user-local")?, None),
                text("explicit-user-lineage-deletion")?,
                device_id,
                text("user-requested-local-purge")?,
                id("policy-local-deletion")?,
                ProducerRef::new(
                    ProducerType::System,
                    id("deletion-verifier")?,
                    text("1.0.0")?,
                ),
            ),
        )
    }

    pub fn new(
        namespace_id: Identifier,
        governance: Governance,
        source_producer: ProducerRef,
        segmenter: ProducerRef,
        deletion: LocalDeletionConfig,
    ) -> Result<Self, ApplicationError> {
        if governance.deletion_state() != DeletionState::Active
            || is_note_producer(&source_producer)
        {
            return Err(ApplicationError::invalid_configuration());
        }
        Ok(Self {
            namespace_id,
            governance,
            source_producer,
            segmenter,
            deletion,
        })
    }

    #[must_use]
    pub const fn namespace_id(&self) -> &Identifier {
        &self.namespace_id
    }
}

impl fmt::Debug for LocalLibraryConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LocalLibraryConfig")
            .field("namespace_id", &self.namespace_id)
            .field("governance", &self.governance)
            .field("source_producer", &self.source_producer)
            .field("segmenter", &self.segmenter)
            .field("deletion", &self.deletion)
            .finish()
    }
}

/// One source-only search hit with a resolvable citation and redacted Debug.
#[derive(Clone, Eq, PartialEq)]
pub struct SourceSearchResult {
    citation: Citation,
    lineage_id: Identifier,
    version: Version,
    title: Option<NonEmptyText>,
    content: NonEmptyText,
    match_kind: SourceMatchKind,
    is_note: bool,
}

impl SourceSearchResult {
    fn from_resolved(
        fragment: &SourceFragment,
        source: &SourceArtifact,
        match_kind: SourceMatchKind,
    ) -> Self {
        let citation = Citation::for_fragment(fragment);
        let fragment = fragment.params();
        let source = source.params();
        Self {
            citation,
            lineage_id: source.lineage_id.clone(),
            version: source.version,
            title: source.title.clone(),
            content: fragment.content.clone(),
            match_kind,
            is_note: is_note_producer(&source.producer),
        }
    }

    #[must_use]
    pub const fn source_id(&self) -> &Identifier {
        self.citation.source_id()
    }

    #[must_use]
    pub const fn citation(&self) -> &Citation {
        &self.citation
    }

    #[must_use]
    pub const fn lineage_id(&self) -> &Identifier {
        &self.lineage_id
    }

    #[must_use]
    pub const fn version(&self) -> Version {
        self.version
    }

    #[must_use]
    pub const fn fragment_id(&self) -> &Identifier {
        self.citation.fragment_id()
    }

    #[must_use]
    pub const fn byte_start(&self) -> u64 {
        self.citation.byte_start()
    }

    #[must_use]
    pub const fn byte_end(&self) -> u64 {
        self.citation.byte_end()
    }

    #[must_use]
    pub fn title(&self) -> Option<&NonEmptyText> {
        self.title.as_ref()
    }

    #[must_use]
    pub const fn title_only(&self) -> bool {
        matches!(
            self.match_kind,
            SourceMatchKind::Title | SourceMatchKind::PartialTitle
        )
    }

    #[must_use]
    pub const fn match_kind(&self) -> SourceMatchKind {
        self.match_kind
    }

    #[must_use]
    pub const fn content(&self) -> &NonEmptyText {
        &self.content
    }

    /// Identifies the input method, not permission to edit this version.
    #[must_use]
    pub const fn is_note(&self) -> bool {
        self.is_note
    }
}

impl fmt::Debug for SourceSearchResult {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SourceSearchResult")
            .field("source_id", self.source_id())
            .field("lineage_id", &self.lineage_id)
            .field("version", &self.version)
            .field("fragment_id", self.fragment_id())
            .field("byte_start", &self.byte_start())
            .field("byte_end", &self.byte_end())
            .field("has_title", &self.title.is_some())
            .field("content_length", &self.content.utf8_len())
            .finish()
    }
}

/// File-backed local library composed behind one UI-facing service.
pub struct LocalLibrary<R> {
    database: SqliteDatabase,
    runtime: R,
    config: LocalLibraryConfig,
}

impl<R> LocalLibrary<R>
where
    R: ApplicationRuntime,
{
    pub fn open(
        database_path: impl AsRef<Path>,
        runtime: R,
        config: LocalLibraryConfig,
    ) -> Result<Self, ApplicationError> {
        let database = SqliteDatabase::open(database_path).map_err(|source| {
            ApplicationError::storage(ApplicationOperation::OpenLibrary, source)
        })?;
        Ok(Self {
            database,
            runtime,
            config,
        })
    }

    /// Opens an existing v6 library after startup inspection, with no creation or upgrade.
    pub fn open_current(
        database_path: &Path,
        runtime: R,
        config: LocalLibraryConfig,
    ) -> Result<Self, ApplicationError> {
        let database = SqliteDatabase::open_current(database_path).map_err(|source| {
            ApplicationError::storage(ApplicationOperation::OpenLibrary, source)
        })?;
        Ok(Self {
            database,
            runtime,
            config,
        })
    }

    /// Create the first local library at a previously unoccupied path.
    pub fn create_new(
        database_path: &Path,
        runtime: R,
        config: LocalLibraryConfig,
    ) -> Result<Self, ApplicationError> {
        let database = SqliteDatabase::create_new(database_path).map_err(|source| {
            ApplicationError::storage(ApplicationOperation::OpenLibrary, source)
        })?;
        Ok(Self {
            database,
            runtime,
            config,
        })
    }

    /// Check an existing v6 library without opening it for ordinary reads or writes.
    pub fn check_recall_repair(
        database_path: &Path,
        config: &LocalLibraryConfig,
    ) -> Result<(), ApplicationError> {
        SqliteDatabase::check_recall_repair(database_path, &config.namespace_id).map_err(|source| {
            ApplicationError::storage(ApplicationOperation::CheckRecallRepair, source)
        })
    }

    /// Explicitly repair recall after a failed v6 open. A fresh check under
    /// the writer lock is required even when the host checked before confirmation.
    pub fn repair_recall(
        database_path: &Path,
        runtime: R,
        config: LocalLibraryConfig,
    ) -> Result<Self, ApplicationError> {
        let database = SqliteDatabase::repair_recall(database_path, &config.namespace_id).map_err(
            |source| ApplicationError::storage(ApplicationOperation::RebuildRecall, source),
        )?;
        Ok(Self {
            database,
            runtime,
            config,
        })
    }

    pub fn reopen_after_recall_failure(
        database_path: &Path,
        runtime: R,
        config: LocalLibraryConfig,
    ) -> Result<Self, ApplicationError> {
        let database =
            SqliteDatabase::reopen_after_recall_failure(database_path, &config.namespace_id)
                .map_err(|source| {
                    ApplicationError::storage(ApplicationOperation::OpenLibrary, source)
                })?;
        Ok(Self {
            database,
            runtime,
            config,
        })
    }

    /// Close this legacy connection before explicit vault preparation or recovery.
    /// The returned runtime and profile retain their existing identities. The host
    /// must also suspend other users of the same library before starting maintenance.
    #[must_use]
    pub fn close(self) -> (R, LocalLibraryConfig) {
        let Self {
            database,
            runtime,
            config,
        } = self;
        drop(database);
        (runtime, config)
    }

    pub fn import_new_source(
        &mut self,
        request: &FileReadRequest,
    ) -> Result<FileCaptureReceipt, ApplicationError> {
        let operation = ApplicationOperation::ImportNewSource;
        let capture = capture::prepare(&mut self.runtime, &self.config, request, None)?;
        self.capture(&capture, operation)
    }

    pub fn update_source(
        &mut self,
        lineage_id: &Identifier,
        request: &FileReadRequest,
    ) -> Result<FileCaptureReceipt, ApplicationError> {
        let operation = ApplicationOperation::UpdateSource;
        let current = self.current_source_for_update(lineage_id)?;
        let capture = capture::prepare(&mut self.runtime, &self.config, request, Some(current))?;
        self.capture(&capture, operation)
    }

    pub fn save_note(
        &mut self,
        format: NoteFormat,
        title: Option<NonEmptyText>,
        body: String,
    ) -> Result<FileCaptureReceipt, ApplicationError> {
        let capture = capture::prepare_note(&mut self.runtime, &self.config, format, title, body)?;
        self.capture(&capture, ApplicationOperation::ImportNewSource)
    }

    pub fn correct_note(
        &mut self,
        lineage_id: &Identifier,
        base_source_id: &Identifier,
        body: String,
    ) -> Result<FileCaptureReceipt, ApplicationError> {
        let current = self.current_source_for_update(lineage_id)?;
        let capture = capture::prepare_note_correction(
            &mut self.runtime,
            &self.config,
            base_source_id,
            body,
            current,
        )?;
        self.capture(&capture, ApplicationOperation::UpdateSource)
    }

    fn current_source_for_update(
        &self,
        lineage_id: &Identifier,
    ) -> Result<(SourceLineageState, SourceArtifact), ApplicationError> {
        let operation = ApplicationOperation::UpdateSource;
        let state = self
            .database
            .resolve_source_lineage(&self.config.namespace_id, lineage_id)
            .map_err(|source| ApplicationError::storage(operation, source))?
            .ok_or_else(|| ApplicationError::lineage_not_found(operation))?;
        let current = self
            .database
            .load_source_artifact(&self.config.namespace_id, state.current_source_id())
            .map_err(|source| ApplicationError::storage(operation, source))?
            .ok_or_else(|| ApplicationError::source_not_found(operation))?;
        Ok((state, current))
    }

    pub fn list_sources(
        &self,
        offset: u64,
        limit: usize,
    ) -> Result<Vec<SourceLineageSummary>, ApplicationError> {
        read::list_sources(&self.database, &self.config, offset, limit)
    }

    pub fn list_source_versions(
        &self,
        lineage_id: &Identifier,
    ) -> Result<Vec<SourceVersionSummary>, ApplicationError> {
        read::list_source_versions(&self.database, &self.config, lineage_id)
    }

    pub fn get_source(
        &self,
        source_id: &Identifier,
    ) -> Result<Option<SourceArtifact>, ApplicationError> {
        read::get_source(&self.database, &self.config, source_id)
    }

    pub fn resolve_source_citations(
        &mut self,
        citations: &[Citation],
        allowed: &[Sensitivity],
    ) -> Result<Vec<Option<SourceCitationEvidence>>, ApplicationError> {
        let operation = ApplicationOperation::ResolveSourceCitations;
        read::validate_citation_batch(citations, allowed)?;
        let now = self.now(operation)?;
        let resolved = self
            .database
            .resolve_source_citations(&self.config.namespace_id, citations)
            .map_err(|error| ApplicationError::storage(operation, error))?;
        Ok(read::visible_citations(resolved, allowed, &now))
    }

    pub fn search_sources(
        &mut self,
        query: NonEmptyText,
        top_k: usize,
        allowed_sensitivities: impl IntoIterator<Item = Sensitivity>,
    ) -> Result<Vec<SourceSearchResult>, ApplicationError> {
        self.search_sources_filtered(
            query,
            top_k,
            allowed_sensitivities,
            SourceSearchFilters::default(),
        )
    }

    pub fn search_sources_filtered(
        &mut self,
        query: NonEmptyText,
        top_k: usize,
        allowed_sensitivities: impl IntoIterator<Item = Sensitivity>,
        filters: SourceSearchFilters,
    ) -> Result<Vec<SourceSearchResult>, ApplicationError> {
        self.search_sources_with_mode(
            query,
            top_k,
            allowed_sensitivities,
            filters,
            SourceSearchMode::Exact,
        )
    }

    pub fn search_sources_with_mode(
        &mut self,
        query: NonEmptyText,
        top_k: usize,
        allowed_sensitivities: impl IntoIterator<Item = Sensitivity>,
        filters: SourceSearchFilters,
        mode: SourceSearchMode,
    ) -> Result<Vec<SourceSearchResult>, ApplicationError> {
        let now = self.now(ApplicationOperation::SearchSources)?;
        let request = read::source_search_request(
            &self.config,
            query,
            now,
            top_k,
            allowed_sensitivities,
            filters,
            mode,
        )?;
        read::search_sources(&self.database, &request)
    }

    pub fn export_source(
        &self,
        source_id: &Identifier,
        request: &FileExportRequest,
    ) -> Result<FileExportReceipt, ApplicationError> {
        read::export_source(&self.database, &self.config, source_id, request)
    }

    /// Deletes every active source version in one lineage and persists canonical evidence.
    pub fn delete_source_lineage(
        &mut self,
        lineage_id: &Identifier,
    ) -> Result<DeletionEvidence, ApplicationError> {
        let operation = ApplicationOperation::DeleteSourceLineage;
        let target_refs = self
            .database
            .resolve_source_lineage_deletion_targets(&self.config.namespace_id, lineage_id)
            .map_err(|source| ApplicationError::storage(operation, source))?;
        if target_refs.is_empty() {
            return Err(ApplicationError::lineage_not_found(operation));
        }
        let planned_components = build_local_purge_targets(&target_refs)
            .map_err(|source| ApplicationError::canonical(operation, source))?;
        let requested_at = self.now(operation)?;
        let started_at = self.now(operation)?;
        let finished_at = self.now(operation)?;
        let delete_request_id =
            self.next_identifier(operation, ApplicationIdentifierKind::DeleteRequest)?;
        let deletion_evidence_id =
            self.next_identifier(operation, ApplicationIdentifierKind::DeletionEvidence)?;
        let request = DeleteRequest::new(DeleteRequestParams {
            delete_request_id,
            namespace_id: self.config.namespace_id.clone(),
            requested_by: self.config.deletion.requested_by.clone(),
            authorization_basis: self.config.deletion.authorization_basis.clone(),
            requested_guarantee: RequestedGuarantee::LocalPurge,
            device_id: self.config.deletion.device_id.clone(),
            target_refs,
            planned_components,
            reason_code: self.config.deletion.reason_code.clone(),
            requested_at,
        })
        .map_err(|source| ApplicationError::canonical(operation, source))?;
        self.database
            .store_delete_request(&request)
            .map_err(|source| ApplicationError::storage(operation, source))?;

        let execution = LocalDeletionExecution::new(
            started_at.clone(),
            EvidenceRef::new(
                EvidenceType::PolicyBasis,
                self.config.deletion.retention_policy_basis.clone(),
            ),
        )
        .map_err(|source| ApplicationError::canonical(operation, source))?;
        let component_results = self
            .database
            .execute_deletion(
                &self.config.namespace_id,
                &request.params().delete_request_id,
                &execution,
            )
            .map_err(|source| ApplicationError::storage(operation, source))?;
        let overall_status = if component_results
            .iter()
            .all(|result| result.params().status == ComponentStatus::Succeeded)
        {
            DeletionOverallStatus::Completed
        } else {
            DeletionOverallStatus::Failed
        };
        let evidence = DeletionEvidence::seal(DeletionEvidenceParams {
            deletion_evidence_id,
            delete_request_id: request.params().delete_request_id.clone(),
            previous_evidence_id: None,
            namespace_id: self.config.namespace_id.clone(),
            device_id: self.config.deletion.device_id.clone(),
            overall_status,
            component_results,
            started_at,
            finished_at: Some(finished_at),
            verified_by: self.config.deletion.verified_by.clone(),
            evidence_digest: (),
        })
        .map_err(|source| ApplicationError::canonical(operation, source))?;
        self.database
            .store_deletion_evidence(&evidence)
            .map_err(|source| ApplicationError::storage(operation, source))?;
        Ok(evidence)
    }

    pub fn deletion_evidence_upgrade_required(&self) -> Result<bool, ApplicationError> {
        self.database
            .deletion_evidence_upgrade_required()
            .map_err(|source| {
                ApplicationError::storage(ApplicationOperation::UpgradeDeletionEvidence, source)
            })
    }

    /// Explicit maintenance. The caller must first suspend other users of the library.
    pub fn upgrade_deletion_evidence(&mut self) -> Result<(), ApplicationError> {
        self.database
            .upgrade_deletion_evidence(&self.config.namespace_id)
            .map_err(|source| {
                ApplicationError::storage(ApplicationOperation::UpgradeDeletionEvidence, source)
            })
    }

    pub fn get_deletion_evidence(
        &self,
        deletion_evidence_id: &Identifier,
    ) -> Result<Option<DeletionEvidence>, ApplicationError> {
        let operation = ApplicationOperation::GetDeletionEvidence;
        self.database
            .load_deletion_evidence(&self.config.namespace_id, deletion_evidence_id)
            .map_err(|source| ApplicationError::storage(operation, source))
    }

    pub fn verify_library(&self) -> Result<(), ApplicationError> {
        self.database.verify_recall_derivations().map_err(|source| {
            ApplicationError::storage(ApplicationOperation::VerifyLibrary, source)
        })
    }

    pub fn rebuild_recall(&mut self) -> Result<(), ApplicationError> {
        self.database
            .rebuild_recall_derivations()
            .map_err(|source| {
                ApplicationError::storage(ApplicationOperation::RebuildRecall, source)
            })
    }

    pub fn recall_profile(&self) -> Result<RecallProfile, ApplicationError> {
        self.database.recall_profile().map_err(|source| {
            ApplicationError::storage(ApplicationOperation::InspectRecallProfile, source)
        })
    }

    pub fn change_recall_profile(
        &mut self,
        target: RecallProfile,
    ) -> Result<RecallProfile, ApplicationError> {
        self.database
            .change_recall_profile(target)
            .map_err(|source| {
                ApplicationError::storage(ApplicationOperation::ChangeRecallProfile, source)
            })
    }

    fn capture(
        &mut self,
        capture: &radishmemory_core::SourceCapture,
        operation: ApplicationOperation,
    ) -> Result<FileCaptureReceipt, ApplicationError> {
        let result = self
            .database
            .capture_source(capture)
            .map_err(|source| ApplicationError::storage(operation, source))?;
        FileCaptureReceipt::from_capture_result(&result)
            .map_err(|source| ApplicationError::file_entry(operation, source))
    }

    fn next_identifier(
        &mut self,
        operation: ApplicationOperation,
        kind: ApplicationIdentifierKind,
    ) -> Result<Identifier, ApplicationError> {
        self.runtime
            .next_identifier(kind)
            .map_err(|source| ApplicationError::identifier_generation(operation, source))
    }

    fn now(&mut self, operation: ApplicationOperation) -> Result<Timestamp, ApplicationError> {
        self.runtime
            .now()
            .map_err(|source| ApplicationError::clock(operation, source))
    }
}

impl<R> fmt::Debug for LocalLibrary<R> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LocalLibrary")
            .field("database", &self.database)
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}
