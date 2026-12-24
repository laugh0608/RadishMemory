use super::*;
use radishmemory_core::compute_exact_bytes_digest;
use radishmemory_file_entry::{FileEntryError, FileEntryErrorCode, FileEntryErrorReason};

// Each thread owns a separate encrypted database, provider and read session.
// Only the destination and the final publication rendezvous are shared.
pub(super) fn compete(exports: &Directory, request: &FileExportRequest, body: &str) -> bool {
    let fixture = Fixture::migrated_with_body(body);
    fs::remove_file(fixture.root.0.join("synthetic.md")).unwrap();
    let library = fixture.open();
    let source = fixture.first.source_id();
    let objects = fixture.objects();
    let database = fs::read(fixture.root.0.join("library.sqlite3")).unwrap();
    let loads = fixture.provider.key_loads();
    let result = library.export_source(source, request);
    assert_eq!(fixture.provider.key_loads(), loads + 1);
    let published = match result {
        Ok(receipt) => {
            assert!(receipt.source_id() == source);
            assert!(receipt.namespace_id() == fixture.first.namespace_id());
            assert!(receipt.lineage_id() == fixture.first.lineage_id());
            assert_eq!(receipt.version(), fixture.first.version());
            assert_eq!(receipt.media_type(), fixture.first.media_type());
            assert_eq!(receipt.content_length(), body.len() as u64);
            assert!(receipt.content_digest() == &compute_exact_bytes_digest(body.as_bytes()));
            true
        }
        Err(error) => {
            assert_eq!(error.operation(), ApplicationOperation::ExportSource);
            assert_eq!(error.code(), ApplicationErrorCode::FileEntry);
            assert_eq!(
                error.reason(),
                crate::ApplicationErrorReason::FileEntryRejected
            );
            assert!(!error.retryable());
            let cause = error
                .source()
                .unwrap()
                .downcast_ref::<FileEntryError>()
                .unwrap();
            assert_eq!(cause.code(), FileEntryErrorCode::DestinationRejected);
            assert_eq!(cause.reason(), FileEntryErrorReason::DestinationExists);
            assert!(!cause.retryable() && cause.source().is_none());
            assert_redacted(&error, &fixture.root);
            assert_redacted(&error, exports);
            assert!(!format!("{error:?} {error} {cause:?} {cause}").contains("contested.md"));
            false
        }
    };
    // The per-call read session must end on both outcomes, even while
    // the encrypted application handle remains live.
    probe(&fixture.root, "writable");
    drop(library);
    assert!(fixture.objects() == objects);
    assert!(fs::read(fixture.root.0.join("library.sqlite3")).unwrap() == database);
    assert_eq!(fixture.provider.key_creations(), 1);
    let original = fixture.open().get_source(source).unwrap().unwrap();
    assert!(original.params().content.as_str() == body);
    published
}
