//! Exercise the real capture coordinator with a fault on one directory instance.
//! Reopen without the fault to observe recovery and exact request replay.
use super::*;
use crate::VaultMaintenanceError;
use crate::capture::tests::{self as captures, BODY, DEVICE, NS};
use crate::capture::{Step as CaptureStep, capture_with_step};
use crate::test_support::{TestDirectory, key};
use CaptureStep::{Committed, Prepared, Published, ReadBack};
use radishmemory_core::{
    Identifier, LocalSearchRequest, NonEmptyText, Sensitivity, SourceCapture, SourceCaptureOutcome,
    SourceCaptureResult, SourceCatalog, SourceCatalogRequest, SourceSearchScope, Timestamp,
};
use rusqlite::{Connection, OpenFlags};
use std::{ffi::OsString, io, sync::OnceLock};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Fault {
    Before(Step),
    AfterPrefix,
}

#[derive(Default)]
pub(super) struct PublicationProbe {
    fault: Option<Fault>,
    attempted: OnceLock<ObjectWrite>,
    triggered: OnceLock<Fault>,
}

impl PublicationProbe {
    fn inject(&self, fault: Fault) -> io::Error {
        self.triggered.set(fault).unwrap();
        io::ErrorKind::StorageFull.into()
    }

    pub(super) fn publish(
        &self,
        directory: &ObjectDirectory,
        write: &ObjectWrite,
        key: &KeyEncryptionKey,
    ) -> Result<PublishedObject> {
        assert!(
            self.attempted.set(write.clone()).is_ok(),
            "unexpected second publication"
        );
        if self.fault == Some(Fault::AfterPrefix) {
            return directory.publish_with_operations(
                write,
                key,
                |_| Ok(()),
                |file, bytes| {
                    file.write_all(&bytes[..20])?;
                    Err(self.inject(Fault::AfterPrefix))
                },
            );
        }
        directory.publish_with_step(write, key, |step| {
            if self.fault == Some(Fault::Before(step)) {
                return Err(SourceVaultError::io(
                    "synthetic publication failure",
                    self.inject(Fault::Before(step)),
                ));
            }
            Ok(())
        })
    }
}

fn trace_capture(
    directory: &ObjectDirectory,
    request: &SourceCapture,
    expected: &[CaptureStep],
) -> std::result::Result<SourceCaptureResult, VaultMaintenanceError> {
    let mut observed = Vec::new();
    let result = capture_with_step(
        directory,
        NS,
        DEVICE,
        request,
        || Ok(key()),
        |step| {
            observed.push(step);
            Ok(())
        },
    );
    assert_eq!(observed, expected);
    result
}

struct FailedCapture {
    root: TestDirectory,
    original: (OsString, Vec<u8>),
    request: SourceCapture,
    write: ObjectWrite,
}

impl FailedCapture {
    fn at(fault: Fault) -> Self {
        let (root, mut directory) = captures::setup(true);
        let mut files = captures::files(&root);
        assert_eq!(files.len(), 1);
        let original = files.pop().unwrap();
        let request = captures::request("source-a", "lineage-a", 1, BODY, None);
        directory.publication_probe = Some(PublicationProbe {
            fault: Some(fault),
            ..Default::default()
        });
        let Err(VaultMaintenanceError::Vault(error)) =
            trace_capture(&directory, &request, &[Prepared])
        else {
            panic!("{fault:?} did not propagate a vault failure");
        };
        assert_eq!(error.code(), SourceVaultErrorCode::Io);
        assert_eq!(error.io_kind(), Some(io::ErrorKind::StorageFull));
        let probe = directory.publication_probe.take().unwrap();
        assert_eq!(probe.triggered.get(), Some(&fault));
        let write = probe.attempted.into_inner().unwrap();

        Self {
            root,
            original,
            request,
            write,
        }
    }

    fn reopen(&self) -> ObjectDirectory {
        ObjectDirectory::open_application_directory(&self.root.0).unwrap()
    }

    fn check_files(&self, directory: &ObjectDirectory, state: AttemptState) {
        let write = &self.write;
        assert_eq!(
            directory
                .inspect_attempt(&write.locator, &write.attempt, &write.metadata, &key())
                .unwrap(),
            state
        );
        let staged = matches!(
            state,
            AttemptState::AuthenticatedStaging
                | AttemptState::AuthenticatedStagingAndPublishedCandidate
        );
        let published = matches!(
            state,
            AttemptState::AuthenticatedPublishedCandidate
                | AttemptState::AuthenticatedStagingAndPublishedCandidate
        );
        assert_eq!(
            fs::read_dir(&directory.staging.path).unwrap().count(),
            usize::from(staged)
        );
        if staged {
            let path = directory.staging_path(&write.locator, &write.attempt);
            assert!(fs::read(path).unwrap() == write.envelope);
        }
        let files = captures::files(&self.root);
        assert_eq!(files.len(), 1 + usize::from(published));
        assert!(files.contains(&self.original));
        if published {
            assert!(fs::read(directory.object_path(&write.locator)).unwrap() == write.envelope);
        }
    }

    // Only run outside a reader or writer session. Match the binding, tip and
    // audit to the specific source, not just to the number of rows in the DB.
    fn check_database(&self, committed: bool) {
        let db = Connection::open_with_flags(
            self.root.0.join("library.sqlite3"),
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        let count = |table: &str| -> i64 {
            db.query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap()
        };
        assert_eq!(count("radishmemory_source_vault_attempts"), 2);
        assert_eq!(count("radishmemory_source_bodies"), 0);
        let check_ids = |table: &str, column: &str, old: &str, new: &str| {
            let sql = format!("SELECT {column} FROM {table}");
            let ids = db
                .prepare(&sql)
                .unwrap()
                .query_map([], |row| row.get::<_, String>(0))
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap();
            assert_eq!(ids.len(), 1 + usize::from(committed), "{table}");
            assert!(ids.iter().any(|id| id == old), "{table}");
            assert_eq!(ids.iter().any(|id| id == new), committed, "{table}");
        };
        for table in [
            "radishmemory_source_artifacts",
            "radishmemory_source_lineage_tips",
            "radishmemory_source_capture_audit",
            "radishmemory_source_vault_references",
        ] {
            check_ids(table, "source_id", "legacy-source", "source-a");
        }
        check_ids(
            "radishmemory_source_origin_bindings",
            "lineage_id",
            "legacy-lineage",
            "lineage-a",
        );
        check_ids(
            "radishmemory_source_fragments",
            "fragment_id",
            "fragment-legacy-source",
            "fragment-source-a",
        );
        check_ids(
            "radishmemory_recall_fts",
            "object_id",
            "fragment-legacy-source",
            "fragment-source-a",
        );

        let state = if committed { "committed" } else { "prepared" };
        let attempts: i64 = db
            .query_row(
                "SELECT count(*) FROM radishmemory_source_vault_attempts
             WHERE source_id='source-a' AND kind='capture' AND state=?1
               AND locator=?2 AND attempt_id=?3 AND origin_binding_id=?4",
                [
                    state,
                    self.write.locator.token(),
                    self.write.attempt.token(),
                    self.request.origin_binding_id().as_str(),
                ],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(attempts, 1);
        let linked: i64 = db.query_row(
            "SELECT count(*) FROM radishmemory_source_vault_references r
             JOIN radishmemory_source_lineage_tips t USING (source_id)
             JOIN radishmemory_source_origin_bindings b USING (namespace_id,lineage_id)
             JOIN radishmemory_source_capture_audit a USING (namespace_id,origin_binding_id,source_id)
             WHERE r.source_id='source-a' AND r.locator=?1 AND r.attempt_id=?2 AND b.origin_binding_id=?3
               AND t.lineage_id='lineage-a' AND t.version=1 AND a.outcome='created'",
            [self.write.locator.token(), self.write.attempt.token(), self.request.origin_binding_id().as_str()],
            |row| row.get(0),
        ).unwrap();
        assert_eq!(linked, i64::from(committed));
    }

    fn check_reader(&self, directory: &ObjectDirectory, committed: bool) {
        let reader = crate::reader::open(directory, NS, DEVICE, || Ok(key())).unwrap();
        let namespace = Identifier::new(NS).unwrap();
        assert_eq!(reader.mutation_pending(&namespace).unwrap(), !committed);
        let catalog = reader
            .list_source_lineages(&SourceCatalogRequest::new(namespace.clone(), 0, 10).unwrap())
            .unwrap();
        assert_eq!(catalog.len(), 1 + usize::from(committed));
        let old = captures::request(
            "legacy-source",
            "legacy-lineage",
            1,
            "Legacy synthetic bytes",
            None,
        );
        for (request, term, visible) in [
            (&old, "legacy", true),
            (&self.request, "capture", committed),
        ] {
            let source = request.source();
            let id = &source.params().source_id;
            assert_eq!(
                catalog.iter().any(|entry| entry.current_source_id() == id),
                visible
            );
            let original = reader.load_source_artifact(&namespace, id).unwrap();
            assert!(original.as_ref() == visible.then_some(source));
            let fragments = reader.load_source_fragments(&namespace, id).unwrap();
            assert!(fragments.as_deref() == visible.then_some(request.fragments()));
            let query = LocalSearchRequest::new(
                namespace.clone(),
                NonEmptyText::new(term).unwrap(),
                Timestamp::parse("2026-09-26T08:00:00Z").unwrap(),
                10,
                [Sensitivity::Personal],
            )
            .unwrap()
            .for_sources(SourceSearchScope::default());
            let hits = reader
                .search_source_hits(&query)
                .unwrap()
                .expect("unresolved search hit");
            assert_eq!(hits.len(), usize::from(visible));
            if visible {
                assert!(&hits[0].source == source && *hits[0].fragment == request.fragments()[0]);
            }
        }
    }

    fn recover(mut self, state: AttemptState) {
        let directory = self.reopen();
        self.check_database(false);
        self.check_files(&directory, state);
        self.check_reader(&directory, false);
        // A request with the same IDs but changed content cannot claim this reservation.
        let changed = captures::request(
            "source-a",
            "lineage-a",
            1,
            "different synthetic bytes",
            None,
        );
        assert!(matches!(
            trace_capture(&directory, &changed, &[]),
            Err(VaultMaintenanceError::Database {
                code: radishmemory_sqlite::SqliteErrorCode::InvalidStoredData,
                reason: Some(radishmemory_sqlite::SqliteStorageReason::CaptureStateMismatch),
                ..
            })
        ));
        self.check_database(false);
        self.check_files(&directory, state);
        drop(directory);
        let recovery: &[CaptureStep] = if state == AttemptState::Absent {
            &[Prepared, Published, Committed, ReadBack]
        } else {
            &[Published, Committed, ReadBack]
        };
        for (outcome, steps) in [
            (SourceCaptureOutcome::Created, recovery),
            (SourceCaptureOutcome::Idempotent, &[]),
        ] {
            let mut reopened = self.reopen();
            reopened.publication_probe = Some(PublicationProbe::default());
            let result = trace_capture(&reopened, &self.request, steps).unwrap();
            assert!(result == SourceCaptureResult::from_source(self.request.source(), outcome));
            let published = reopened
                .publication_probe
                .take()
                .unwrap()
                .attempted
                .into_inner();
            if state == AttemptState::Absent && outcome == SourceCaptureOutcome::Created {
                // No staged bytes survived creation failure. Only this case can
                // reseal; the request and its source locator must stay fixed.
                let replacement = published.expect("missing replacement publication");
                assert!(replacement.metadata == self.write.metadata);
                assert!(replacement.locator == self.write.locator);
                assert!(replacement.attempt != self.write.attempt);
                assert!(replacement.envelope != self.write.envelope);
                self.write = replacement;
            } else {
                assert!(published.is_none(), "unexpected repeat publication");
            }
            self.check_database(true);
            self.check_files(&reopened, AttemptState::AuthenticatedPublishedCandidate);
            self.check_reader(&reopened, true);
        }
    }
}

#[test]
fn directory_sync_failures_keep_uncommitted_sources_hidden_and_recover_once() {
    for (point, state) in [
        (Step::StagingSync, AttemptState::AuthenticatedStaging),
        (
            Step::ObjectDirectorySync,
            AttemptState::AuthenticatedStagingAndPublishedCandidate,
        ),
        (
            Step::CleanupSync,
            AttemptState::AuthenticatedPublishedCandidate,
        ),
    ] {
        FailedCapture::at(Fault::Before(point)).recover(state);
    }
}

#[test]
fn complete_attempts_recover_once_and_only_absence_requires_resealing() {
    for (point, state) in [
        (Step::Create, AttemptState::Absent),
        (Step::Flush, AttemptState::AuthenticatedStaging),
        (Step::FileSync, AttemptState::AuthenticatedStaging),
        (Step::StagingReadBack, AttemptState::AuthenticatedStaging),
        (Step::Publish, AttemptState::AuthenticatedStaging),
        (
            Step::PublishedReadBack,
            AttemptState::AuthenticatedStagingAndPublishedCandidate,
        ),
        (
            Step::RemoveStaging,
            AttemptState::AuthenticatedStagingAndPublishedCandidate,
        ),
    ] {
        FailedCapture::at(Fault::Before(point)).recover(state);
    }
}

#[test]
fn empty_and_partial_staging_block_open_and_retry_without_changing_the_attempt() {
    for (fault, length) in [(Fault::Before(Step::Write), 0), (Fault::AfterPrefix, 20)] {
        let case = FailedCapture::at(fault);
        let directory = case.reopen();
        let stage = directory.staging_path(&case.write.locator, &case.write.attempt);
        let staging = directory.staging.path.clone();
        let unchanged = || {
            case.check_database(false);
            assert!(captures::files(&case.root) == std::slice::from_ref(&case.original));
            assert_eq!(fs::read_dir(&staging).unwrap().count(), 1);
            assert!(fs::read(&stage).unwrap() == case.write.envelope[..length]);
        };
        unchanged();
        let Err(VaultMaintenanceError::Vault(error)) =
            crate::reader::open(&directory, NS, DEVICE, || Ok(key()))
        else {
            panic!("{fault:?} must block the reader");
        };
        assert_eq!(error.code(), SourceVaultErrorCode::InvalidEnvelope);
        unchanged();
        drop(directory);
        let reopened = case.reopen();
        let Err(VaultMaintenanceError::Vault(error)) = trace_capture(&reopened, &case.request, &[])
        else {
            panic!("{fault:?} must block retry");
        };
        assert_eq!(error.code(), SourceVaultErrorCode::InvalidEnvelope);
        unchanged();
    }
}
