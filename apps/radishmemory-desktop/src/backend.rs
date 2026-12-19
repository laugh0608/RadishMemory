//! Shared controller backend; original plaintext capture lives only in this worker-owned value.
use radishmemory_application::*;
use radishmemory_source_vault::{CaptureAbandonmentTarget, LibraryProvider};

use crate::{DesktopError, DesktopErrorCode, DesktopErrorReason};

pub(crate) enum Library<R: ApplicationRuntime, P: LibraryProvider> {
    Plain(LocalLibrary<R>),
    Encrypted {
        library: EncryptedLibrary<R, P>,
        capture: Option<Box<SourceCapture>>,
        deletion: Option<Box<DeleteRequest>>,
    },
}

macro_rules! read {
    ($self:ident, $method:ident($($arg:expr),*)) => {
        match $self {
            Self::Plain(library) => library.$method($($arg),*),
            Self::Encrypted { library, .. } => library.$method($($arg),*),
        }
    };
}

impl<R: ApplicationRuntime, P: LibraryProvider> Library<R, P> {
    pub(crate) fn list_sources(
        &self,
        offset: u64,
        limit: usize,
    ) -> Result<Vec<SourceLineageSummary>, ApplicationError> {
        read!(self, list_sources(offset, limit))
    }
    pub(crate) fn list_source_versions(
        &self,
        id: &Identifier,
    ) -> Result<Vec<SourceVersionSummary>, ApplicationError> {
        read!(self, list_source_versions(id))
    }
    pub(crate) fn search_sources(
        &mut self,
        query: NonEmptyText,
        limit: usize,
        sensitivity: [Sensitivity; 1],
        filters: SourceSearchFilters,
        mode: SourceSearchMode,
    ) -> Result<Vec<SourceSearchResult>, ApplicationError> {
        read!(
            self,
            search_sources_with_mode(query, limit, sensitivity, filters, mode)
        )
    }
    pub(crate) fn get_source(
        &self,
        id: &Identifier,
    ) -> Result<Option<SourceArtifact>, ApplicationError> {
        read!(self, get_source(id))
    }
    pub(crate) fn resolve_source_citations(
        &mut self,
        citations: &[Citation],
    ) -> Result<Vec<Option<SourceCitationEvidence>>, ApplicationError> {
        read!(
            self,
            resolve_source_citations(citations, &[Sensitivity::Personal])
        )
    }
    pub(crate) fn export_source(
        &self,
        id: &Identifier,
        request: &FileExportRequest,
    ) -> Result<FileExportReceipt, ApplicationError> {
        read!(self, export_source(id, request))
    }
    pub(crate) fn verify_library(&self) -> Result<(), ApplicationError> {
        match self {
            Self::Plain(l) => l.verify_library(),
            Self::Encrypted { library, .. } => library.verify_library().map(|_| ()),
        }
    }
    pub(crate) fn rebuild_recall(&mut self) -> Result<(), ApplicationError> {
        match self {
            Self::Plain(l) => l.rebuild_recall(),
            Self::Encrypted { library, .. } => library.rebuild_recall().map(|_| ()),
        }
    }
    pub(crate) fn plain_recall_profile(&self) -> Result<Option<RecallProfile>, ApplicationError> {
        match self {
            Self::Plain(library) => library.recall_profile().map(Some),
            Self::Encrypted { .. } => Ok(None), // Obtained from the authenticated read snapshot.
        }
    }
    pub(crate) fn plain_evidence_upgrade_required(&self) -> Result<bool, ApplicationError> {
        match self {
            Self::Plain(library) => library.deletion_evidence_upgrade_required(),
            Self::Encrypted { .. } => Ok(false), // Encrypted state comes from the authenticated snapshot.
        }
    }

    pub(crate) fn upgrade_deletion_evidence(&mut self) -> Result<(), ApplicationError> {
        read!(self, upgrade_deletion_evidence())
    }

    pub(crate) fn change_recall_profile(
        &mut self,
        target: RecallProfile,
    ) -> Result<RecallProfile, ApplicationError> {
        match self {
            Self::Plain(library) => library.change_recall_profile(target),
            Self::Encrypted { library, .. } => library
                .change_recall_profile(target)
                .map(|report| report.recall_profile),
        }
    }
    pub(crate) fn import_new_source(
        &mut self,
        request: &FileReadRequest,
    ) -> Result<FileCaptureReceipt, ApplicationError> {
        match self {
            Self::Plain(l) => l.import_new_source(request),
            Self::Encrypted {
                library, capture, ..
            } => {
                let prepared = library.prepare_import_new_source(request)?;
                commit_prepared(library, capture, prepared)
            }
        }
    }
    pub(crate) fn update_source(
        &mut self,
        id: &Identifier,
        request: &FileReadRequest,
    ) -> Result<FileCaptureReceipt, ApplicationError> {
        match self {
            Self::Plain(l) => l.update_source(id, request),
            Self::Encrypted {
                library, capture, ..
            } => {
                let prepared = library.prepare_update_source(id, request)?;
                commit_prepared(library, capture, prepared)
            }
        }
    }
    pub(crate) fn save_note(
        &mut self,
        format: NoteFormat,
        title: Option<NonEmptyText>,
        body: String,
    ) -> Result<FileCaptureReceipt, ApplicationError> {
        match self {
            Self::Plain(library) => library.save_note(format, title, body),
            Self::Encrypted {
                library, capture, ..
            } => {
                let prepared = library.prepare_save_note(format, title, body)?;
                commit_prepared(library, capture, prepared)
            }
        }
    }
    pub(crate) fn correct_note(
        &mut self,
        lineage: &Identifier,
        base: &Identifier,
        body: String,
    ) -> Result<FileCaptureReceipt, ApplicationError> {
        match self {
            Self::Plain(library) => library.correct_note(lineage, base, body),
            Self::Encrypted {
                library, capture, ..
            } => {
                let prepared = library.prepare_correct_note(lineage, base, body)?;
                commit_prepared(library, capture, prepared)
            }
        }
    }
    pub(crate) fn delete_source_lineage(
        &mut self,
        id: &Identifier,
    ) -> Result<DeletionEvidence, ApplicationError> {
        match self {
            Self::Plain(l) => l.delete_source_lineage(id),
            Self::Encrypted {
                library, deletion, ..
            } => {
                *deletion = Some(Box::new(library.prepare_source_lineage_deletion(id)?));
                let evidence = library.execute_source_lineage_deletion(
                    deletion.as_ref().expect("prepared deletion"),
                )?;
                if evidence.params().overall_status == DeletionOverallStatus::Completed {
                    *deletion = None;
                }
                Ok(evidence)
            }
        }
    }
    pub(crate) fn holds_original(&self) -> bool {
        matches!(
            self,
            Self::Encrypted {
                capture: Some(_),
                ..
            } | Self::Encrypted {
                deletion: Some(_),
                ..
            }
        )
    }
    pub(crate) fn holds_capture(&self) -> bool {
        matches!(
            self,
            Self::Encrypted {
                capture: Some(_),
                ..
            }
        )
    }
    pub(crate) fn recovery(
        &self,
    ) -> Result<(Option<CaptureAbandonmentTarget>, Vec<DeleteRequest>), DesktopError> {
        match self {
            Self::Plain(_) => Ok((None, Vec::new())),
            Self::Encrypted { library, .. } => Ok((
                library.inspect_capture_abandonment().map_err(app_error)?,
                library.unfinished_delete_requests().map_err(app_error)?,
            )),
        }
    }
    pub(crate) fn retry(&mut self) -> Result<Option<DeletionEvidence>, DesktopError> {
        let Self::Encrypted {
            library,
            capture,
            deletion,
        } = self
        else {
            return Err(recovery_required());
        };
        if let Some(request) = capture {
            library.capture_source(request).map_err(app_error)?;
            *capture = None;
            Ok(None)
        } else if let Some(request) = deletion {
            let evidence = library
                .execute_source_lineage_deletion(request)
                .map_err(app_error)?;
            if evidence.params().overall_status == DeletionOverallStatus::Completed {
                *deletion = None;
            }
            Ok(Some(evidence))
        } else {
            Err(recovery_required())
        }
    }
    pub(crate) fn resume_delete(
        &mut self,
        request: DeleteRequest,
    ) -> Result<Option<DeletionEvidence>, DesktopError> {
        let Self::Encrypted { deletion, .. } = self else {
            return Err(recovery_required());
        };
        *deletion = Some(Box::new(request));
        self.retry()
    }
    pub(crate) fn abandon(
        &mut self,
        target: &CaptureAbandonmentTarget,
    ) -> Result<(), DesktopError> {
        let Self::Encrypted {
            library, capture, ..
        } = self
        else {
            return Err(recovery_required());
        };
        library.abandon_capture(target).map_err(app_error)?;
        *capture = None;
        Ok(())
    }
}
fn commit_prepared<R: ApplicationRuntime, P: LibraryProvider>(
    library: &EncryptedLibrary<R, P>,
    capture: &mut Option<Box<SourceCapture>>,
    prepared: SourceCapture,
) -> Result<FileCaptureReceipt, ApplicationError> {
    // The worker gates new writes while an original request is held.
    let request = capture.insert(Box::new(prepared));
    let receipt = library.capture_source(request)?;
    *capture = None;
    Ok(receipt)
}

pub(crate) fn app_error(error: ApplicationError) -> DesktopError {
    DesktopError::application(&error)
}
pub(crate) fn recovery_required() -> DesktopError {
    DesktopError::without_source(
        DesktopErrorCode::LocalLibrary,
        DesktopErrorReason::RecoveryRequired,
        false,
    )
}
