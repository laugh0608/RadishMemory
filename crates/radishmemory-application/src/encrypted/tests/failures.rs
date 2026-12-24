use super::*;

#[test]
fn damaged_migration_never_advances_or_opens_on_repeated_resume() {
    use radishmemory_sqlite::{SqliteErrorCode, SqliteStorageReason};
    #[derive(Clone, Copy, Debug)]
    enum Damage {
        LegacyBody,
        AttemptDigest,
        PublishedObject,
    }
    for damage in [
        Damage::LegacyBody,
        Damage::AttemptDigest,
        Damage::PublishedObject,
    ] {
        let fixture = Fixture::legacy();
        fixture.location().initialize_key().unwrap();
        let version = if matches!(damage, Damage::LegacyBody) {
            fixture.sql("UPDATE radishmemory_source_bodies SET content = X'41'");
            7
        } else {
            fixture.provider.interrupt_next_migration_after_publish();
            assert!(fixture.location().migrate_bodies().is_err());
            let mut objects = fixture.objects();
            assert_eq!(objects.len(), 1);
            assert_eq!(fixture.scalar("SELECT count(*) FROM radishmemory_source_vault_migration WHERE state='migrating'"), 1);
            assert_eq!(
                fixture.scalar(
                    "SELECT count(*) FROM radishmemory_source_vault_attempts WHERE state='prepared'"
                ),
                1
            );
            assert_eq!(
                fixture.scalar("SELECT count(*) FROM radishmemory_source_vault_references"),
                0
            );
            if matches!(damage, Damage::AttemptDigest) {
                fixture.sql("UPDATE radishmemory_source_vault_attempts SET digest_value = printf('%064d', 0)");
            } else {
                let (path, bytes) = &mut objects[0];
                *bytes.last_mut().unwrap() ^= 1;
                fs::write(path, bytes).unwrap();
            }
            8
        };
        let db = fixture.root.0.join("library.sqlite3");
        let database = fs::read(&db).unwrap();
        let objects = fixture.objects();
        let unchanged = || {
            assert_eq!(fixture.scalar("PRAGMA user_version"), version);
            assert_eq!(
                fixture.scalar("SELECT count(*) FROM radishmemory_source_bodies"),
                1
            );
            assert_eq!(
                fixture.scalar("SELECT count(*) FROM radishmemory_source_capture_audit"),
                1
            );
            // Do not print the database, object paths or envelope bytes on failure.
            assert!(fs::read(&db).unwrap() == database, "{damage:?}");
            assert!(fixture.objects() == objects, "{damage:?}");
            assert_eq!(fixture.provider.key_creations(), 1);
        };
        unchanged();
        for _ in 0..2 {
            let error = fixture.location().migrate_bodies().unwrap_err();
            assert_redacted(&error, &fixture.root);
            match damage {
                Damage::LegacyBody | Damage::AttemptDigest => assert!(
                    matches!(
                        error.vault_failure(),
                        Some(VaultMaintenanceError::Database {
                            code: SqliteErrorCode::InvalidStoredData,
                            reason: Some(SqliteStorageReason::StoredIntegrityMismatch),
                            ..
                        })
                    ),
                    "{damage:?}: {error:?}"
                ),
                Damage::PublishedObject => assert_eq!(
                    vault_code(&error),
                    Some(SourceVaultErrorCode::AuthenticationFailed)
                ),
            }
            unchanged();
            let error = fixture.location().open(Runtime::default()).unwrap_err();
            assert_eq!(error.code(), ApplicationErrorCode::SourceVault);
            assert_redacted(&error, &fixture.root);
            unchanged();
        }
    }
}

#[cfg(unix)]
#[test]
fn encrypted_export_rejects_a_symlink_without_touching_its_target() {
    use radishmemory_file_entry::{FileEntryError, FileEntryErrorReason};
    let fixture = Fixture::migrated();
    let library = fixture.open();
    let exports = Directory::new();
    let protected = fixture.root.0.join("outside.md");
    fs::write(&protected, b"synthetic preexisting bytes").unwrap();
    let target = exports.0.join("result.md");
    std::os::unix::fs::symlink(&protected, &target).unwrap();
    let request = FileExportRequest::new(&target, vec![exports.0.clone()]).unwrap();
    let error = library
        .export_source(fixture.first.source_id(), &request)
        .unwrap_err();
    assert_eq!(error.code(), ApplicationErrorCode::FileEntry);
    assert_eq!(
        error
            .source()
            .unwrap()
            .downcast_ref::<FileEntryError>()
            .unwrap()
            .reason(),
        FileEntryErrorReason::DestinationNotAllowed
    );
    assert_redacted(&error, &fixture.root);
    assert_redacted(&error, &exports);
    assert!(fs::read_link(&target).unwrap() == protected);
    assert!(fs::read(&protected).unwrap() == b"synthetic preexisting bytes");
    assert_eq!(fs::read_dir(&exports.0).unwrap().count(), 1);
}

// The v1 synthetic fixture fits a single segment. Check each field's identity
// and length so a layout change cannot silently change the fault being tested.
fn damage_field(bytes: &mut [u8], field: u8, length: usize, index: usize) {
    let magic = b"RMOBJ\x01";
    assert!(bytes.starts_with(magic));
    let mut rest = &mut bytes[magic.len()..];
    for tag in 1..=16 {
        assert_eq!(rest[0], tag);
        let size = u32::from_be_bytes(rest[1..5].try_into().unwrap()) as usize;
        let (value, next) = rest[5..].split_at_mut(size);
        if tag == field {
            assert_eq!(size, length);
            value[index] ^= 1;
            return;
        }
        rest = next;
    }
    panic!("missing test field")
}

#[test]
fn authentication_failures_have_bounded_diagnostics_across_application_operations() {
    let sealed_len = BODY.len() + 16;
    for (damage, field, length, index) in [
        ("stream nonce", 13, 19, 0),
        ("wrap nonce", 14, 24, 0),
        ("ciphertext", 16, sealed_len, 0),
        ("tag", 16, sealed_len, sealed_len - 1),
    ] {
        let fixture = Fixture::migrated();
        let mut library = fixture.open();
        let (path, mut bytes) = fixture.objects().remove(0);
        damage_field(&mut bytes, field, length, index);
        fs::write(path, bytes).unwrap();
        assert_object_blocked(&fixture, &mut library, damage, |error| {
            assert_eq!(
                vault_code(error),
                Some(SourceVaultErrorCode::AuthenticationFailed),
                "{damage}"
            );
            assert_eq!(
                error.reason(),
                crate::ApplicationErrorReason::SourceVaultFailure
            );
            // Match the entire diagnostic chain. Do not print the actual
            // strings on mismatch, even for synthetic keys or paths.
            let operation = error.operation();
            assert!(error.to_string() == "encrypted local library operation failed");
            assert!(
                format!("{error:?}")
                    == format!(
                        "ApplicationError {{ operation: {operation:?}, code: SourceVault, reason: SourceVaultFailure, retryable: false, has_source: true }}"
                    )
            );
            let cause = error.source().unwrap();
            assert!(cause.source().is_none());
            // The stream nonce prefix is authenticated with the wrapped key too.
            let reason = if field == 16 {
                "ciphertext stream authentication failed"
            } else {
                "wrapped data encryption key authentication failed"
            };
            assert!(
                cause.to_string()
                    == format!(
                        "vault maintenance failed: source vault AuthenticationFailed: {reason}"
                    )
            );
            assert!(
                format!("{cause:?}")
                    == format!(
                        "Vault(SourceVaultError {{ code: AuthenticationFailed, reason: {reason:?}, io_kind: None, os_code: None }})"
                    )
            );
        });
    }
}
