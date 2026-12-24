use super::*;
use radishmemory_core::{EgressPolicy, ProducerType, RetentionMode, RetentionRule, Sensitivity};
use radishmemory_core::{
    Governance, ProducerRef, SourceArtifactParams, SourceOriginKind, Timestamp,
};

static NEXT_TEST_DIRECTORY: AtomicU64 = AtomicU64::new(0);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new(label: &str) -> Self {
        let sequence = NEXT_TEST_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "radishmemory-export-unit-{label}-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("synthetic export directory must be created");
        Self(path)
    }

    fn target(&self) -> PathBuf {
        self.0.join("exported.txt")
    }

    fn request(&self) -> FileExportRequest {
        FileExportRequest::new(self.target(), vec![self.0.clone()])
            .expect("synthetic export request must be valid")
    }

    fn assert_no_temporary(&self) {
        let names = fs::read_dir(&self.0)
            .expect("synthetic directory must be readable")
            .map(|entry| {
                entry
                    .expect("synthetic directory entry must be readable")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect::<Vec<_>>();
        assert!(
            names
                .iter()
                .all(|name| !name.starts_with(".radishmemory-export-"))
        );
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("synthetic export directory must be removed");
    }
}

fn identifier(value: &str) -> Identifier {
    Identifier::new(value).expect("synthetic identifier must be valid")
}

fn nonempty(value: &str) -> NonEmptyText {
    NonEmptyText::new(value).expect("synthetic text must be nonempty")
}

fn synthetic_source(deletion_state: DeletionState) -> SourceArtifact {
    let content = nonempty("Synthetic managed export bytes.\r\n");
    SourceArtifact::new(SourceArtifactParams {
        source_id: identifier("source-export-1"),
        lineage_id: identifier("lineage-export-1"),
        version: Version::new(1).expect("synthetic version must be valid"),
        namespace_id: identifier("namespace-export-1"),
        source_kind: SourceKind::Text,
        media_type: MediaType::TextPlain,
        content_length: content.utf8_len() as u64,
        content_digest: compute_exact_bytes_digest(content.as_str().as_bytes()),
        content,
        title: None,
        origin_kind: SourceOriginKind::ExplicitUserInput,
        origin_ref: Some(nonempty("origin-binding-export-1")),
        observed_at: Timestamp::parse("2026-08-28T10:00:00Z")
            .expect("synthetic timestamp must be valid"),
        captured_at: Timestamp::parse("2026-08-28T10:00:01Z")
            .expect("synthetic timestamp must be valid"),
        supersedes_source_ids: vec![],
        governance: Governance::new(
            Sensitivity::Personal,
            EgressPolicy::LocalOnly,
            RetentionRule::new(RetentionMode::UntilDeleted, None, None)
                .expect("synthetic retention must be valid"),
            deletion_state,
            identifier("policy-local-only"),
        )
        .expect("synthetic governance must be valid"),
        producer: ProducerRef::new(
            ProducerType::Parser,
            identifier("file-entry-parser"),
            nonempty("1"),
        ),
        created_at: Timestamp::parse("2026-08-28T10:00:01Z")
            .expect("synthetic timestamp must be valid"),
    })
    .expect("synthetic source must be valid")
}

#[test]
fn p1_f16_temporary_write_failure_preserves_retryable_cause_and_cleans_task_file() {
    let directory = TestDirectory::new("write-failure");
    let source = synthetic_source(DeletionState::Active);
    let error = export_managed_source_with_operations(
        &source,
        &directory.request(),
        |_, _| {
            Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "synthetic write timeout",
            ))
        },
        |_| {},
    )
    .expect_err("temporary write failure must reject export");

    assert_eq!(error.reason(), FileEntryErrorReason::IoFailure);
    assert!(error.retryable());
    let source = std::error::Error::source(&error)
        .and_then(|source| source.downcast_ref::<std::io::Error>())
        .expect("real IO cause must be retained");
    assert_eq!(source.kind(), std::io::ErrorKind::TimedOut);
    assert!(!format!("{error:?}").contains("synthetic write timeout"));
    assert!(!directory.target().exists());
    directory.assert_no_temporary();
}

#[test]
fn p1_f16_publication_race_never_overwrites_target_and_cleans_task_file() {
    let directory = TestDirectory::new("publish-race");
    let source = synthetic_source(DeletionState::Active);
    let error = export_managed_source_with_operations(
        &source,
        &directory.request(),
        write_export_bytes,
        |target| fs::write(target, b"concurrent owner bytes").expect("race target must exist"),
    )
    .expect_err("concurrent target must reject publication");

    assert_eq!(error.reason(), FileEntryErrorReason::DestinationExists);
    assert!(!error.retryable());
    assert!(std::error::Error::source(&error).is_none());
    assert_eq!(
        fs::read(directory.target()).expect("race target must remain readable"),
        b"concurrent owner bytes"
    );
    directory.assert_no_temporary();
}

#[test]
fn non_active_source_is_rejected_before_any_filesystem_write() {
    let directory = TestDirectory::new("non-active");
    let source = synthetic_source(DeletionState::Pending);
    let error = export_managed_source(&source, &directory.request())
        .expect_err("pending source must not export");

    assert_eq!(error.reason(), FileEntryErrorReason::CanonicalConflict);
    assert!(!directory.target().exists());
    directory.assert_no_temporary();
}

#[test]
fn destination_outside_allowed_root_is_rejected_before_write() {
    let allowed = TestDirectory::new("allowed-root");
    let outside = TestDirectory::new("outside-root");
    let source = synthetic_source(DeletionState::Active);
    let request = FileExportRequest::new(outside.target(), vec![allowed.0.clone()])
        .expect("absolute export request shape must be valid");
    let error =
        export_managed_source(&source, &request).expect_err("outside destination must not export");

    assert_eq!(error.reason(), FileEntryErrorReason::DestinationNotAllowed);
    assert!(!outside.target().exists());
    allowed.assert_no_temporary();
    outside.assert_no_temporary();
}

#[cfg(unix)]
#[test]
fn symlink_parent_below_allowed_root_is_rejected_before_write() {
    use std::os::unix::fs::symlink;

    let allowed = TestDirectory::new("parent-symlink-allowed");
    let outside = TestDirectory::new("parent-symlink-outside");
    let linked_parent = allowed.0.join("linked-parent");
    symlink(&outside.0, &linked_parent).expect("synthetic parent symlink must be created");
    let target = linked_parent.join("exported.txt");
    let source = synthetic_source(DeletionState::Active);
    let request = FileExportRequest::new(&target, vec![allowed.0.clone()])
        .expect("absolute export request must be valid");
    let error =
        export_managed_source(&source, &request).expect_err("symlink parent must not export");

    assert_eq!(error.reason(), FileEntryErrorReason::DestinationNotAllowed);
    assert!(!outside.target().exists());
    allowed.assert_no_temporary();
    outside.assert_no_temporary();
}
