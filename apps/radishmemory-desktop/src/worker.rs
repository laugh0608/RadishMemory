//! One worker owns all storage and original retry requests. UI gets data snapshots only.
use crate::backend::{Library, app_error, recovery_required};
use crate::controller::{EditPosition, LibraryView, QuestionInput};
use crate::{
    ApplicationPaths, DesktopError, DesktopErrorCode, DesktopErrorReason, LibraryController,
    ProductionRuntime, load_or_create_host_profile,
};
use radishmemory_application::*;
use radishmemory_source_vault::{CaptureAbandonmentTarget, LibraryProvider, PlatformKeyProvider};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::{self, JoinHandle};

const SOURCE_CHANGED: &str = "Source changed or is unavailable. The library view was refreshed.";

pub(crate) enum Command {
    StartLibrary,
    OpenPlain,
    OpenEncrypted,
    InitializeKey,
    Migrate,
    Verify,
    Rebuild,
    CheckPlainRecallRepair,
    RebuildPlainRecall,
    ChangeRecallProfile(RecallProfile),
    UpgradeDeletionEvidence,
    Refresh,
    Import(FileReadRequest),
    Update(FileReadRequest),
    SaveNote(NoteFormat, Option<NonEmptyText>, String),
    CorrectNote(Identifier, Identifier, String),
    ReadOriginal { edit: bool },
    Export(FileExportRequest),
    Search(SearchQuery),
    CatalogPage(u64),
    SelectLineage(Identifier),
    SelectVersion(Identifier),
    SelectResult(Identifier, Identifier, Identifier, Option<usize>),
    OpenSearchSource(Identifier, usize),
    EditSearchLine(Identifier, usize),
    AddComparison(Identifier),
    RemoveComparison(Identifier),
    RefreshComparison,
    OpenComparisonSource(Identifier),
    PreviewQuestion(QuestionInput, SourceSearchFilters),
    RunLocalAnswer,
    OpenQuestionSource(usize),
    DismissQuestion,
    Delete,
    RetryOriginal,
    ResumeDelete(Identifier),
    InspectRecovery,
    Abandon,
    Shutdown,
}

impl Command {
    pub(crate) fn withdraws_question(&self) -> bool {
        matches!(
            self,
            Self::StartLibrary
                | Self::OpenPlain
                | Self::OpenEncrypted
                | Self::InitializeKey
                | Self::Migrate
                | Self::Refresh
                | Self::Rebuild
                | Self::RebuildPlainRecall
                | Self::ChangeRecallProfile(_)
                | Self::UpgradeDeletionEvidence
                | Self::Import(_)
                | Self::Update(_)
                | Self::SaveNote(..)
                | Self::CorrectNote(..)
                | Self::Delete
                | Self::RetryOriginal
                | Self::ResumeDelete(_)
                | Self::Abandon
                | Self::Search(_)
                | Self::AddComparison(_)
                | Self::RefreshComparison
                | Self::PreviewQuestion(..)
                | Self::DismissQuestion
        )
    }
}

pub(crate) struct SearchQuery {
    pub text: String,
    pub filters: SourceSearchFilters,
}

#[cfg(test)]
impl From<&str> for SearchQuery {
    fn from(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            filters: SourceSearchFilters::default(),
        }
    }
}

#[derive(Default)]
pub(crate) struct Snapshot {
    pub startup: StartupState,
    pub view: Option<LibraryView>,
    pub original: Option<SourceArtifact>,
    pub original_offset: usize,
    pub edit_position: Option<EditPosition>,
    pub capture_completed: bool,
    pub encrypted: bool,
    pub recall_profile: Option<RecallProfile>,
    pub deletion_evidence_upgrade_required: bool,
    pub plain_repair_available: bool,
    pub plain_repair_checked: bool,
    pub holds_original: bool,
    pub holds_capture: bool,
    pub abandonment_available: bool,
    pub recovery_known: bool,
    pub deletion_requests: Vec<Identifier>,
    pub last_deletion: Option<DeletionEvidence>,
    pub message: Option<String>,
    pub error: Option<DesktopError>,
    pub refresh_error: Option<DesktopError>,
}

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug)]
pub(crate) enum StartupState {
    #[default]
    Unavailable,
    Existing(LibraryFormat),
    NewAcceptanceLibrary,
}

pub(crate) struct Engine<P: LibraryProvider, F: Fn() -> P> {
    paths: ApplicationPaths,
    acceptance: Option<crate::startup::AcceptanceLocation>,
    provider: F,
    controller: Option<LibraryController<ProductionRuntime, P>>,
    startup: StartupState,
    encrypted: bool,
    recall_profile: Option<RecallProfile>,
    deletion_evidence_upgrade_required: bool,
    plain_repair_available: bool,
    checked_plain_repair: Option<crate::HostProfile>,
    target: Option<CaptureAbandonmentTarget>,
    deletions: Vec<DeleteRequest>,
    recovery_known: bool,
    view_valid: bool,
    observation: bool,
    plain_consumed: bool,
    encrypted_consumed: bool,
    #[cfg(test)]
    after_observed_action: Option<Box<dyn FnOnce()>>,
}
impl<P: LibraryProvider, F: Fn() -> P> Engine<P, F> {
    pub(crate) fn new(paths: ApplicationPaths, provider: F) -> Self {
        Self {
            paths,
            acceptance: None,
            provider,
            controller: None,
            startup: StartupState::default(),
            encrypted: false,
            recall_profile: None,
            deletion_evidence_upgrade_required: false,
            plain_repair_available: false,
            checked_plain_repair: None,
            target: None,
            deletions: Vec::new(),
            recovery_known: false,
            view_valid: false,
            observation: false,
            plain_consumed: false,
            encrypted_consumed: false,
            #[cfg(test)]
            after_observed_action: None,
        }
    }
    fn existing_plain_profile(&self) -> Result<crate::HostProfile, DesktopError> {
        if !self.plain_repair_available
            || self.encrypted
            || self.controller.is_some()
            || !self.paths.database_exists()?
        {
            return Err(recovery_required());
        }
        match &self.acceptance {
            Some(location) => location.load_profile(),
            None => crate::profile::load_profile(&self.paths),
        }
    }
    fn location(&self) -> Result<EncryptedLibraryLocation<P>, DesktopError> {
        if !self.paths.database_exists()? {
            return Err(missing_database());
        }
        self.paths.prepare_existing_directory()?;
        let profile = crate::profile::load_profile(&self.paths)?;
        let config = LocalLibraryConfig::phase1_local(
            profile.namespace_id().clone(),
            profile.device_id().clone(),
        )
        .map_err(app_error)?;
        EncryptedLibraryLocation::with_provider(
            self.paths.data_directory(),
            config,
            (self.provider)(),
        )
        .map_err(app_error)
    }
    fn controller(&mut self) -> Result<&mut LibraryController<ProductionRuntime, P>, DesktopError> {
        self.controller.as_mut().ok_or_else(recovery_required)
    }
    fn invalidate_recovery(&mut self) {
        self.recovery_known = false;
        self.target = None;
        self.deletions.clear();
    }
    fn inspect(&mut self) -> Result<(), DesktopError> {
        self.invalidate_recovery();
        if let Some(controller) = &mut self.controller {
            let (target, deletions) = controller.backend().recovery()?;
            self.target = target;
            self.deletions = deletions;
        } else if self.encrypted {
            self.target = self
                .location()?
                .inspect_capture_abandonment()
                .map_err(app_error)?;
            // Deletion discovery requires successful authenticated open, not an empty fallback.
            return Err(recovery_required());
        }
        self.recovery_known = true;
        Ok(())
    }
    fn refresh_after_write(&mut self, snapshot: &mut Snapshot) {
        self.invalidate_recovery();
        snapshot.refresh_error = self
            .controller()
            .and_then(LibraryController::refresh_sources)
            .and_then(|()| self.inspect())
            .err();
    }
    fn held(&mut self) -> bool {
        self.controller
            .as_mut()
            .is_some_and(|c| c.backend().holds_original())
    }
    fn blocked(&mut self) -> bool {
        !self.view_valid
            || self.held()
            || self.target.is_some()
            || !self.deletions.is_empty()
            || !self.recovery_known
    }

    fn start_library(
        &mut self,
        command: Command,
        snapshot: &mut Snapshot,
    ) -> Result<(), DesktopError> {
        self.controller = None;
        self.encrypted = false;
        let previous = std::mem::take(&mut self.startup);
        let retrying_repair = self.plain_repair_available;
        let path = self.paths.database_path();
        let exists = self.paths.database_exists()?;
        let profile = if exists {
            crate::profile::load_profile(&self.paths)?
        } else {
            if matches!(previous, StartupState::Existing(_))
                || !self
                    .paths
                    .is_fresh_library_directory(self.acceptance.is_some())?
            {
                return Err(missing_database());
            }
            if let Some(location) = &self.acceptance {
                let profile = location.load_profile()?;
                if matches!(command, Command::StartLibrary) {
                    self.startup = StartupState::NewAcceptanceLibrary;
                    return Ok(());
                }
                profile
            } else {
                load_or_create_host_profile(&self.paths, &mut ProductionRuntime)?
            }
        };
        let config = LocalLibraryConfig::phase1_local(
            profile.namespace_id().clone(),
            profile.device_id().clone(),
        )
        .map_err(app_error)?;
        let format = if exists {
            inspect_library_format(path, &config).map_err(app_error)?
        } else {
            LibraryFormat::Plaintext
        };
        if self.observation && format != LibraryFormat::EncryptedObjects {
            return Err(recovery_required());
        }
        self.startup = StartupState::Existing(format);
        if format != LibraryFormat::Plaintext {
            self.plain_repair_available = false;
            if matches!(command, Command::OpenPlain) {
                return Err(recovery_required());
            }
            if self.observation {
                snapshot.message =
                    Some("Key-read observation is ready; open encrypted objects once.".into());
            }
            return Ok(());
        }
        if exists {
            self.paths.prepare_existing_directory()?;
        }

        let library = if retrying_repair {
            LocalLibrary::reopen_after_recall_failure(path, ProductionRuntime, config)
        } else if exists {
            LocalLibrary::open_current(path, ProductionRuntime, config)
        } else {
            LocalLibrary::create_new(path, ProductionRuntime, config)
        }
        .map_err(|error| {
            self.plain_repair_available = retrying_repair || error.is_recall_open_mismatch();
            app_error(error)
        })?;
        self.recall_profile = Some(library.recall_profile().map_err(app_error)?);
        self.deletion_evidence_upgrade_required = library
            .deletion_evidence_upgrade_required()
            .map_err(app_error)?;
        self.controller = Some(LibraryController::from_library(Library::Plain(library))?);
        self.inspect()?;
        self.plain_repair_available = false;
        snapshot.message = Some("Legacy plaintext library opened.".into());
        Ok(())
    }

    fn perform(&mut self, command: Command, snapshot: &mut Snapshot) -> Result<(), DesktopError> {
        let checked_plain_repair = self.checked_plain_repair.take();
        if self.observation {
            let allowed = match command {
                Command::StartLibrary if !self.plain_consumed && !self.encrypted_consumed => {
                    self.plain_consumed = true;
                    true
                }
                Command::OpenEncrypted if !self.encrypted_consumed => {
                    self.encrypted_consumed = true;
                    true
                }
                _ => false,
            };
            if !allowed {
                return Err(observation_error(
                    DesktopErrorReason::KeyReadObservationConsumed,
                ));
            }
        }
        // Invalidate recovery even if the pinned profile check fails before the
        // action starts. A previous target must not remain actionable on failure.
        if matches!(command, Command::OpenEncrypted)
            || (self.encrypted && matches!(command, Command::Refresh))
        {
            self.invalidate_recovery();
        }
        if let Some(location) = &self.acceptance {
            location.load_profile()?;
        }
        let changes_library = matches!(
            command,
            Command::StartLibrary
                | Command::OpenPlain
                | Command::OpenEncrypted
                | Command::InitializeKey
                | Command::Migrate
        );
        if changes_library {
            if self.held() {
                return Err(recovery_required());
            }
            self.invalidate_recovery();
            if !matches!(command, Command::StartLibrary | Command::OpenPlain) {
                self.plain_repair_available = false;
            }
        }
        if matches!(
            command,
            Command::Import(_)
                | Command::Update(_)
                | Command::SaveNote(..)
                | Command::CorrectNote(..)
                | Command::ReadOriginal { edit: true }
                | Command::EditSearchLine(..)
                | Command::Delete
                | Command::ChangeRecallProfile(_)
        ) && self.blocked()
        {
            return Err(recovery_required());
        }
        if self.deletion_evidence_upgrade_required
            && matches!(command, Command::Delete | Command::ResumeDelete(_))
        {
            return Err(recovery_required());
        }
        if matches!(
            command,
            Command::SelectResult(..)
                | Command::OpenSearchSource(..)
                | Command::AddComparison(_)
                | Command::RemoveComparison(_)
                | Command::RefreshComparison
                | Command::OpenComparisonSource(_)
                | Command::PreviewQuestion(..)
                | Command::RunLocalAnswer
                | Command::OpenQuestionSource(_)
        ) && !self.view_valid
        {
            return Err(recovery_required());
        }
        if matches!(
            command,
            Command::ReadOriginal { edit: true } | Command::EditSearchLine(..)
        ) && !self
            .controller()?
            .selected_version()
            .is_some_and(|version| version.current() && is_note_producer(version.producer()))
        {
            return Err(crate::controller::selection_invalid());
        }
        match command {
            Command::StartLibrary | Command::OpenPlain => self.start_library(command, snapshot)?,
            Command::OpenEncrypted => {
                self.controller = None;
                self.encrypted = true;
                let location = self.location()?;
                #[cfg(test)]
                let after = self.after_observed_action.take();
                let open = || {
                    let result = location
                        .open_with_snapshot(
                            ProductionRuntime,
                            crate::controller::CATALOG_READ_LIMIT,
                        )
                        .map_err(app_error);
                    #[cfg(test)]
                    if let Some(after) = after {
                        after();
                    }
                    result
                };
                let (library, read_snapshot) = if self.observation {
                    // Profile is rechecked above and by location(); create rechecks the pinned trace path.
                    let trace = self
                        .acceptance
                        .as_mut()
                        .and_then(|location| location.trace.take())
                        .ok_or_else(|| {
                            observation_error(DesktopErrorReason::KeyReadObservationConsumed)
                        })?;
                    radishmemory_source_vault::key_read_observation::with_trace(trace, open)
                        .map_err(|error| match error {
                            radishmemory_source_vault::key_read_observation::TraceFailure::Business(error) => error,
                            radishmemory_source_vault::key_read_observation::TraceFailure::Observation(_) => observation_error(DesktopErrorReason::KeyReadObservationFailed),
                        })?
                } else {
                    open()?
                };
                self.controller = Some(LibraryController::from_encrypted_snapshot(
                    library,
                    &read_snapshot,
                ));
                self.recall_profile = Some(read_snapshot.recall_profile);
                self.deletion_evidence_upgrade_required =
                    read_snapshot.deletion_evidence_upgrade_required;
                self.target = read_snapshot.abandonment_target;
                self.deletions = read_snapshot.deletion_requests;
                self.recovery_known = true;
                self.startup = StartupState::Existing(LibraryFormat::EncryptedObjects);
                snapshot.message = Some(
                    "Encrypted source objects opened. FTS still contains full plaintext.".into(),
                );
            }
            Command::InitializeKey | Command::Migrate => {
                self.controller = None; // Drop legacy database before migration/provider access.
                self.encrypted = false;
                self.startup = StartupState::Unavailable;
                self.recovery_known = false;
                let location = self.location()?;
                if matches!(command, Command::InitializeKey) {
                    location.initialize_key().map_err(app_error)?;
                    self.startup = StartupState::Existing(LibraryFormat::MigrationPending);
                    snapshot.message =
                        Some("Key checkpoint prepared. Explicitly migrate bodies next.".into());
                } else {
                    location.migrate_bodies().map_err(app_error)?;
                    self.startup = StartupState::Existing(LibraryFormat::EncryptedObjects);
                    snapshot.message = Some(
                        "Body migration finished. Explicitly open encrypted objects next.".into(),
                    );
                }
            }
            Command::Verify | Command::Rebuild => {
                if self.encrypted {
                    let location = self.location()?;
                    let report = if matches!(command, Command::Verify) {
                        location.verify_library()
                    } else {
                        location.rebuild_recall()
                    }
                    .map_err(app_error)?;
                    snapshot.message = Some(format!(
                        "Verified {} objects; pending captures: {}; abandonment pending: {}; deletion pending objects: {}; derivations rebuilt: {}.",
                        report.committed_objects_verified,
                        report.pending_captures,
                        report.abandonment_pending,
                        report.deletion_pending_objects,
                        report.derivations_rebuilt
                    ));
                } else if matches!(command, Command::Verify) {
                    self.controller()?.verify()?;
                    snapshot.message = Some("Canonical facts and recall verified.".into());
                } else {
                    self.controller()?.rebuild()?;
                    snapshot.message = Some("Derived recall rebuilt from verified facts.".into());
                }
            }
            Command::CheckPlainRecallRepair | Command::RebuildPlainRecall => {
                let profile = self.existing_plain_profile()?;
                let config = LocalLibraryConfig::phase1_local(
                    profile.namespace_id().clone(),
                    profile.device_id().clone(),
                )
                .map_err(app_error)?;
                let path = self.paths.database_path();
                if matches!(command, Command::CheckPlainRecallRepair) {
                    LocalLibrary::<ProductionRuntime>::check_recall_repair(path, &config)
                        .map_err(app_error)?;
                    self.checked_plain_repair = Some(profile);
                    snapshot.message = Some(
                        "Plaintext repair inputs verified. Confirm to rebuild derived recall."
                            .into(),
                    );
                } else {
                    if checked_plain_repair.as_ref() != Some(&profile) {
                        return Err(recovery_required());
                    }
                    let library = LocalLibrary::repair_recall(path, ProductionRuntime, config)
                        .map_err(app_error)?;
                    self.recall_profile = Some(library.recall_profile().map_err(app_error)?);
                    self.deletion_evidence_upgrade_required = library
                        .deletion_evidence_upgrade_required()
                        .map_err(app_error)?;
                    self.controller =
                        Some(LibraryController::from_library(Library::Plain(library))?);
                    self.inspect()?;
                    self.plain_repair_available = false;
                    snapshot.message =
                        Some("Plaintext recall rebuilt and verified. Library reopened.".into());
                }
            }
            Command::ChangeRecallProfile(target) => {
                self.recall_profile = Some(self.controller()?.change_recall_profile(target)?);
                snapshot.message = Some(match target {
                    RecallProfile::HanPhraseV1 => "Chinese phrase search enabled for saved text.".into(),
                    RecallProfile::HanPhraseV2 => "Search now matches source titles and saved text.".into(),
                    RecallProfile::LegacyUnicode61 => "Legacy search restored. Chinese short-term recall is limited again. Other library formats are unchanged.".into(),
                });
            }
            Command::UpgradeDeletionEvidence => {
                if !self.view_valid {
                    return Err(recovery_required());
                }
                self.controller()?
                    .backend()
                    .upgrade_deletion_evidence()
                    .map_err(app_error)?;
                self.deletion_evidence_upgrade_required = false;
                snapshot.message = Some(
                    "Deletion receipts upgraded. Existing receipts and requests were preserved."
                        .into(),
                );
            }
            Command::Refresh => {
                if self.encrypted {
                    let read_snapshot = self.controller()?.refresh_encrypted_snapshot()?;
                    self.recall_profile = Some(read_snapshot.recall_profile);
                    self.deletion_evidence_upgrade_required =
                        read_snapshot.deletion_evidence_upgrade_required;
                    self.target = read_snapshot.abandonment_target;
                    self.deletions = read_snapshot.deletion_requests;
                    self.recovery_known = true;
                } else {
                    self.controller()?.refresh_sources()?;
                    self.recall_profile = self
                        .controller()?
                        .backend()
                        .plain_recall_profile()
                        .map_err(app_error)?;
                    self.deletion_evidence_upgrade_required = self
                        .controller()?
                        .backend()
                        .plain_evidence_upgrade_required()
                        .map_err(app_error)?;
                    self.inspect()?;
                }
            }
            Command::Import(request) => {
                self.controller()?.import_source(&request)?;
                snapshot.message = Some("Capture committed; original request released.".into());
            }
            Command::Update(request) => {
                self.controller()?.update_selected(&request)?;
                snapshot.message = Some("Capture committed; original request released.".into());
            }
            Command::SaveNote(format, title, body) => {
                self.controller()?.save_note(format, title, body)?;
                snapshot.capture_completed = true;
                snapshot.message = Some("Note saved to the library.".into());
            }
            Command::CorrectNote(lineage, base, body) => {
                let receipt = self.controller()?.correct_note(&lineage, &base, body)?;
                snapshot.capture_completed = true;
                snapshot.message = Some(
                    match receipt.outcome() {
                        FileCaptureOutcome::Idempotent => "The note already has this text.",
                        _ => "Note corrected. The previous version is in Version history.",
                    }
                    .into(),
                );
            }
            Command::ReadOriginal { edit } => {
                if !self.view_valid {
                    return Err(recovery_required());
                }
                snapshot.original = self.controller()?.selected_original()?;
                snapshot.edit_position =
                    (edit && snapshot.original.is_some()).then(EditPosition::default);
                if snapshot.original.is_none() {
                    snapshot.message = Some(SOURCE_CHANGED.into());
                }
            }
            Command::Export(request) => {
                self.controller()?.export_selected(&request)?;
                snapshot.message = Some("Managed bytes exported without overwrite.".into());
            }
            Command::Search(query) => {
                self.controller()?
                    .search_filtered(&query.text, query.filters)?;
            }
            Command::CatalogPage(offset) => self.controller()?.show_catalog_page(offset)?,
            Command::SelectLineage(id) => self.controller()?.select_lineage(&id)?,
            Command::SelectVersion(id) => self.controller()?.select_source_version(&id)?,
            Command::SelectResult(lineage, source, fragment, preview_start) => {
                if !self.controller()?.select_search_result(
                    &lineage,
                    &source,
                    &fragment,
                    preview_start,
                )? {
                    snapshot.message = Some(SOURCE_CHANGED.into());
                }
            }
            Command::OpenSearchSource(id, start) => {
                if let Some((original, offset)) =
                    self.controller()?.open_search_source(&id, start)?
                {
                    snapshot.original = Some(original);
                    snapshot.original_offset = offset;
                } else {
                    snapshot.message = Some(SOURCE_CHANGED.into());
                }
            }
            Command::EditSearchLine(id, start) => {
                if let Some((original, position)) =
                    self.controller()?.edit_search_line(&id, start)?
                {
                    snapshot.original = Some(original);
                    snapshot.edit_position = Some(position);
                } else {
                    snapshot.message = Some(SOURCE_CHANGED.into());
                }
            }
            Command::AddComparison(id) => self.controller()?.add_to_comparison(&id)?,
            Command::RemoveComparison(id) => self.controller()?.remove_from_comparison(&id),
            Command::RefreshComparison => self.controller()?.refresh_comparison()?,
            Command::OpenComparisonSource(id) => {
                if let Some((original, offset)) = self.controller()?.open_comparison_source(&id)? {
                    snapshot.original = Some(original);
                    snapshot.original_offset = offset;
                }
            }
            Command::PreviewQuestion(input, filters) => {
                self.controller()?.preview_question(input, filters)?
            }
            Command::RunLocalAnswer => self.controller()?.run_local_answer()?,
            Command::OpenQuestionSource(index) => {
                if let Some((original, offset)) = self.controller()?.open_question_source(index)? {
                    snapshot.original = Some(original);
                    snapshot.original_offset = offset;
                }
            }
            Command::DismissQuestion => {}
            Command::Delete => {
                snapshot.last_deletion = Some(self.controller()?.delete_selected_lineage()?);
            }
            Command::RetryOriginal => {
                let was_capture = self.controller()?.backend().holds_capture();
                snapshot.last_deletion = self.controller()?.backend().retry()?;
                snapshot.capture_completed = was_capture;
                snapshot.message =
                    Some("Original request executed; inspect deletion evidence if present.".into());
                self.refresh_after_write(snapshot);
            }
            Command::ResumeDelete(id) => {
                if self.held() {
                    return Err(recovery_required());
                }
                let request = self
                    .deletions
                    .iter()
                    .find(|r| r.params().delete_request_id == id)
                    .cloned()
                    .ok_or_else(recovery_required)?;
                snapshot.last_deletion = self.controller()?.backend().resume_delete(request)?;
                self.refresh_after_write(snapshot);
            }
            Command::InspectRecovery => self.inspect()?,
            Command::Abandon => {
                // User confirmed exactly the target retained by the preceding inspect.
                let target = self.target.as_ref().ok_or_else(recovery_required)?;
                if let Some(controller) = &mut self.controller {
                    controller.backend().abandon(target)?;
                } else {
                    self.location()?
                        .abandon_capture(target)
                        .map_err(app_error)?;
                }
                snapshot.message =
                    Some("Exact uncommitted capture abandoned; committed sources retained.".into());
                self.refresh_after_write(snapshot);
            }
            Command::Shutdown => return Err(recovery_required()),
        }
        Ok(())
    }
    pub(crate) fn execute(&mut self, command: Command) -> Snapshot {
        if command.withdraws_question()
            && let Some(controller) = &mut self.controller
        {
            controller.clear_question();
        }
        let refreshes = matches!(
            command,
            Command::StartLibrary
                | Command::OpenPlain
                | Command::OpenEncrypted
                | Command::Refresh
                | Command::RebuildPlainRecall
                | Command::ChangeRecallProfile(_)
                | Command::RetryOriginal
                | Command::ResumeDelete(_)
                | Command::Abandon
        );
        let resuming_deletion = matches!(command, Command::ResumeDelete(_));
        let mut snapshot = Snapshot::default();
        snapshot.error = self.perform(command, &mut snapshot).err();
        if snapshot.error.is_some() {
            self.view_valid = false;
            if self.observation {
                self.controller = None;
                self.invalidate_recovery();
            }
        } else if refreshes {
            self.view_valid = true;
        }
        if let Some(controller) = &mut self.controller {
            if self.view_valid {
                snapshot.view = Some(controller.snapshot());
            }
            snapshot.holds_original = controller.backend().holds_original();
            snapshot.holds_capture = controller.backend().holds_capture();
            if snapshot.refresh_error.is_none() {
                snapshot.refresh_error = controller.refresh_error.take();
            }
        }
        if snapshot.refresh_error.is_some() {
            snapshot.view = None;
            self.view_valid = false;
        }
        if resuming_deletion && !self.view_valid {
            // Discovery is stale on failure, including a rejected pinned profile.
            // The backend retains any original request that still needs an explicit retry.
            self.invalidate_recovery();
        }
        snapshot.recall_profile = if snapshot.view.is_some() {
            self.recall_profile
        } else {
            None
        };
        snapshot.deletion_evidence_upgrade_required =
            snapshot.view.is_some() && self.deletion_evidence_upgrade_required;
        snapshot.encrypted = self.encrypted;
        snapshot.startup = self.startup;
        snapshot.plain_repair_available = self.plain_repair_available;
        snapshot.plain_repair_checked = self.checked_plain_repair.is_some();
        snapshot.abandonment_available = self.target.is_some();
        snapshot.recovery_known = self.recovery_known;
        snapshot.deletion_requests = self
            .deletions
            .iter()
            .map(|r| r.params().delete_request_id.clone())
            .collect();
        snapshot
    }
}

fn missing_database() -> DesktopError {
    DesktopError::without_source(
        DesktopErrorCode::ApplicationDirectory,
        DesktopErrorReason::DatabaseMissing,
        false,
    )
}

pub(crate) struct Worker {
    sender: Sender<Command>,
    receiver: Receiver<Snapshot>,
    thread: Option<JoinHandle<()>>,
    pub busy: bool,
    pub stopped: bool,
}
impl Worker {
    pub(crate) fn start() -> Result<Self, DesktopError> {
        Self::start_with_startup(crate::startup::Startup::default())
    }
    pub(crate) fn start_with_startup(
        startup: crate::startup::Startup,
    ) -> Result<Self, DesktopError> {
        crate::logging::install()?;
        Self::spawn(move || Self::engine(startup, PlatformKeyProvider::new))
    }
    fn engine<P: LibraryProvider, F: Fn() -> P>(
        startup: crate::startup::Startup,
        provider: F,
    ) -> Result<Engine<P, F>, DesktopError> {
        match startup {
            crate::startup::Startup::Default => {
                Ok(Engine::new(ApplicationPaths::resolve()?, provider))
            }
            crate::startup::Startup::Acceptance(location) => {
                location.load_profile()?;
                let mut engine = Engine::new(location.paths()?, provider);
                engine.observation = location.trace.is_some();
                engine.acceptance = Some(location);
                Ok(engine)
            }
        }
    }
    fn spawn<P, F, B>(build: B) -> Result<Self, DesktopError>
    where
        P: LibraryProvider + 'static,
        F: Fn() -> P + 'static,
        B: FnOnce() -> Result<Engine<P, F>, DesktopError> + Send + 'static,
    {
        let (sender, commands) = mpsc::channel();
        let (results, receiver) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("radishmemory-library".into())
            .spawn(move || {
                let mut engine = match build() {
                    Ok(engine) => engine,
                    Err(error) => {
                        let _ = results.send(Snapshot {
                            error: Some(error),
                            ..Snapshot::default()
                        });
                        return;
                    }
                };
                while let Ok(command) = commands.recv() {
                    if matches!(command, Command::Shutdown) {
                        break;
                    }
                    if results.send(engine.execute(command)).is_err() {
                        break;
                    }
                }
            })
            .map_err(|_| stopped())?;
        Ok(Self {
            sender,
            receiver,
            thread: Some(thread),
            busy: false,
            stopped: false,
        })
    }
    pub(crate) fn send(&mut self, command: Command) -> Result<(), DesktopError> {
        if self.stopped {
            return Err(stopped());
        }
        if self.busy {
            return Err(recovery_required());
        }
        self.sender.send(command).map_err(|_| {
            self.stopped = true;
            stopped()
        })?;
        self.busy = true;
        Ok(())
    }
    pub(crate) fn poll(&mut self) -> Option<Snapshot> {
        match self.receiver.try_recv() {
            Ok(snapshot) => {
                self.busy = false;
                Some(snapshot)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) if !self.stopped => {
                self.busy = false;
                self.stopped = true;
                Some(Snapshot {
                    error: Some(stopped()),
                    ..Snapshot::default()
                })
            }
            Err(TryRecvError::Disconnected) => None,
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.sender.send(Command::Shutdown);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
fn stopped() -> DesktopError {
    DesktopError::without_source(
        DesktopErrorCode::Runtime,
        DesktopErrorReason::WorkerStopped,
        false,
    )
}

#[cfg(test)]
pub(crate) mod tests;

fn observation_error(reason: DesktopErrorReason) -> DesktopError {
    DesktopError::without_source(DesktopErrorCode::Runtime, reason, false)
}
