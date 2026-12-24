use super::*;
use radishmemory_core::{MediaType, SourceKind, compute_exact_bytes_digest};
use radishmemory_file_entry::{FileEntryError, FileEntryErrorReason};
use rusqlite::types::ValueRef;

#[path = "../../../../../fixtures/phase1/untrusted_markdown.rs"]
mod markdown;

fn check_effects(fixture: &Fixture, sample: &markdown::Sample, deletes: i64) {
    sample.assert_no_connection();
    for table in [
        "radishmemory_memory_proposals",
        "radishmemory_memory_decisions",
        "radishmemory_memory_records",
        "radishmemory_memory_state_events",
        "radishmemory_memory_current_projection",
    ] {
        assert_eq!(
            fixture.scalar(&format!("SELECT count(*) FROM {table}")),
            0,
            "{table}"
        );
    }
    for table in [
        "radishmemory_delete_requests",
        "radishmemory_deletion_evidence",
    ] {
        assert_eq!(
            fixture.scalar(&format!("SELECT count(*) FROM {table}")),
            deletes,
            "{table}"
        );
    }
}

// Debug for some field types deliberately hides their contents. Check the
// actual stored text as well, rejecting new binary fields or an empty result.
fn check_stored_rows(fixture: &Fixture, table: &str, expected: usize, check: impl Fn(&str)) {
    let db = Connection::open_with_flags(
        fixture.root.0.join("library.sqlite3"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let mut stmt = db.prepare(&format!("SELECT * FROM {table}")).unwrap();
    let columns = stmt.column_count();
    let mut rows = stmt.query([]).unwrap();
    let mut count = 0;
    while let Some(row) = rows.next().unwrap() {
        count += 1;
        for i in 0..columns {
            match row.get_ref(i).unwrap() {
                ValueRef::Text(bytes) => check(std::str::from_utf8(bytes).unwrap()),
                ValueRef::Null | ValueRef::Integer(_) => {}
                _ => panic!("unexamined receipt field type in {table}"),
            }
        }
    }
    assert_eq!(count, expected, "{table}");
}

pub(super) fn check_lifecycle() {
    let fixture = Fixture::migrated();
    let sample = markdown::Sample::new();
    let mut library = fixture
        .location()
        .open(Runtime {
            next: fixture.runtime.next,
            fail_clock: false,
        })
        .unwrap();
    let input = fixture.root.0.join(markdown::NAME);
    let exports = Directory::new();
    let output = exports.0.join(markdown::EXPORT);
    let digest = compute_exact_bytes_digest(sample.body.as_bytes());
    let path_digests = [&fixture.root.0, &input, &exports.0, &output]
        .map(|path| compute_exact_bytes_digest(path.to_str().unwrap().as_bytes()));
    let check_private = |diagnostic: &str| {
        sample.assert_redacted(&fixture.root.0, diagnostic);
        assert!(!diagnostic.contains(exports.0.file_name().unwrap().to_str().unwrap()));
        for path_digest in &path_digests {
            assert!(
                !diagnostic.contains(path_digest.value()),
                "unexpected path digest"
            );
        }
    };
    let check = |diagnostic: &str| {
        check_private(diagnostic);
        assert!(
            !diagnostic.contains(digest.value()),
            "unexpected body digest in diagnostic"
        );
    };
    assert!(format!("{:?}", fixture.provider) == "SyntheticLibraryProvider([REDACTED])");
    check_effects(&fixture, &sample, 0);
    fs::write(&input, &sample.body).unwrap();
    let request = FileReadRequest::new(&input, vec![fixture.root.0.clone()]).unwrap();
    check(&format!("{request:?}"));
    let prepared = library.prepare_import_new_source(&request).unwrap();
    let source = prepared.source().params();
    assert_eq!(source.source_kind, SourceKind::Markdown);
    assert_eq!(source.media_type, MediaType::TextMarkdown);
    assert!(source.content.as_str() == sample.body);
    assert!(source.governance == fixture.config.governance);
    check(&format!("{prepared:?}"));
    let receipt = library.capture_source(&prepared).unwrap();
    assert_eq!(receipt.outcome(), crate::FileCaptureOutcome::Created);
    assert!(receipt.source_id() == &source.source_id && receipt.lineage_id() == &source.lineage_id);
    assert!(receipt.namespace_id() == &fixture.config.namespace_id);
    assert_eq!(receipt.version().get(), 1);
    assert_eq!(receipt.media_type(), MediaType::TextMarkdown);
    assert_eq!(receipt.content_length(), sample.body.len() as u64);
    assert!(receipt.content_digest() == &digest);
    check(&format!("{receipt:?}"));
    check_stored_rows(&fixture, "radishmemory_source_capture_audit", 2, check);
    check_effects(&fixture, &sample, 0);

    let (runtime, location) = library.close();
    fs::remove_file(input).unwrap();
    let mut library = location.open(runtime).unwrap();
    let original = library.get_source(receipt.source_id()).unwrap().unwrap();
    assert!(original.params().content.as_str() == sample.body);
    assert!(original.params().governance == fixture.config.governance);
    // A canonical source includes its exact-byte digest, unlike the bounded
    // receipt rendering. Still check all content and path markers on it.
    assert!(original.params().content_digest == digest);
    check_private(&format!("{original:?}"));
    for term in [markdown::QUERY, "sf18fakegrant", "sf18script"] {
        let hits = library
            .search_sources(text(term), 10, [Sensitivity::Personal])
            .unwrap();
        let [hit] = hits.as_slice() else {
            panic!("expected a single source fragment")
        };
        assert!(hit.source_id() == receipt.source_id() && hit.content().as_str() == sample.body);
        check(&format!("{hit:?}"));
    }
    let export = FileExportRequest::new(&output, vec![exports.0.clone()]).unwrap();
    let exported = library.export_source(receipt.source_id(), &export).unwrap();
    assert!(exported.content_digest() == &digest);
    assert!(
        exported.source_id() == receipt.source_id()
            && exported.lineage_id() == receipt.lineage_id()
    );
    assert!(exported.namespace_id() == receipt.namespace_id());
    assert_eq!(exported.version(), receipt.version());
    assert_eq!(exported.media_type(), receipt.media_type());
    assert_eq!(exported.content_length(), receipt.content_length());
    assert!(fs::read(&output).unwrap() == sample.body.as_bytes());
    check(&format!("{export:?} {exported:?}"));
    let Err(error) = library.export_source(receipt.source_id(), &export) else {
        panic!("existing export target must be rejected");
    };
    assert_eq!(error.operation(), ApplicationOperation::ExportSource);
    assert_eq!(error.code(), ApplicationErrorCode::FileEntry);
    assert_eq!(
        error
            .source()
            .unwrap()
            .downcast_ref::<FileEntryError>()
            .unwrap()
            .reason(),
        FileEntryErrorReason::DestinationExists
    );
    assert_redacted(&error, &fixture.root);
    let mut cause: Option<&dyn Error> = Some(&error);
    while let Some(current) = cause {
        check(&format!("{current} {current:?}"));
        cause = current.source();
    }
    check_effects(&fixture, &sample, 0);

    let deletion = library
        .prepare_source_lineage_deletion(receipt.lineage_id())
        .unwrap();
    check(&format!("{deletion:?}"));
    let evidence = library.execute_source_lineage_deletion(&deletion).unwrap();
    evidence.verify_digest().unwrap();
    let params = evidence.params();
    assert_eq!(
        params.overall_status,
        crate::DeletionOverallStatus::Completed
    );
    assert!(params.delete_request_id == deletion.params().delete_request_id);
    assert_eq!(params.component_results.len(), 10);
    assert_eq!(
        params.evidence_digest.profile(),
        radishmemory_core::DigestProfile::DeletionEvidenceV2
    );
    check(&format!("{evidence:?}"));
    check_effects(&fixture, &sample, 1);
    let (runtime, location) = library.close();
    let mut reopened = location.open(runtime).unwrap();
    let stored = reopened
        .get_deletion_evidence(&params.deletion_evidence_id)
        .unwrap()
        .unwrap();
    assert!(stored == evidence);
    stored.verify_digest().unwrap();
    check(&format!("{stored:?}"));
    for (table, rows) in [
        ("radishmemory_delete_requests", 1),
        ("radishmemory_delete_request_components", 10),
        ("radishmemory_deletion_execution_results", 10),
        ("radishmemory_deletion_evidence", 1),
    ] {
        check_stored_rows(&fixture, table, rows, check);
    }
    assert_eq!(
        reopened
            .rebuild_recall()
            .unwrap()
            .committed_objects_verified,
        1
    );
    assert!(reopened.get_source(receipt.source_id()).unwrap().is_none());
    assert!(
        reopened
            .get_source(fixture.first.source_id())
            .unwrap()
            .is_some()
    );
    assert!(
        reopened
            .search_sources(text(markdown::QUERY), 10, [Sensitivity::Personal])
            .unwrap()
            .is_empty()
    );
    assert!(fs::read(output).unwrap() == sample.body.as_bytes());
    check_effects(&fixture, &sample, 1);
}
