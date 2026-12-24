use super::*;
use radishmemory_source_vault::ObjectLocator;
use radishmemory_sqlite::{SqliteErrorCode, SqliteStorageReason};
use rusqlite::ffi;
use std::path::Path;

fn database(fixture: &Fixture) -> Connection {
    let db = Connection::open(fixture.root.0.join("library.sqlite3")).unwrap();
    db.pragma_update(None, "foreign_keys", true).unwrap();
    assert!(
        db.pragma_query_value(None, "foreign_keys", |r| r.get::<_, bool>(0))
            .unwrap()
    );
    db
}

fn assert_consistent(db: &Connection) {
    let violations: i64 = db
        .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(violations, 0);
}

pub(super) fn reference(db: &Connection, source: &Identifier) -> (String, String) {
    db.query_row(
        "SELECT locator, attempt_id FROM radishmemory_source_vault_references WHERE source_id=?1",
        [source.as_str()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .unwrap()
}

fn rejected(result: rusqlite::Result<usize>, expected: i32) {
    let Err(rusqlite::Error::SqliteFailure(error, _)) = result else {
        panic!("expected a SQLite constraint failure");
    };
    assert_eq!(error.extended_code, expected);
}

pub(super) fn reject_reference_conflicts(fixture: &Fixture, second: Option<&Identifier>) {
    let before = fixture.objects();
    let db = database(fixture);
    let first = fixture.first.source_id();
    let original = reference(&db, first);
    let unused = "0".repeat(64);
    assert!(unused != original.0 && unused != original.1);
    rejected(
        db.execute(
            "INSERT INTO radishmemory_source_vault_references(source_id, locator, attempt_id)
         VALUES(?1, ?2, ?2)",
            [first.as_str(), &unused],
        ),
        ffi::SQLITE_CONSTRAINT_PRIMARYKEY,
    );
    if let Some(second) = second {
        let other = reference(&db, second);
        assert!(unused != other.0 && unused != other.1);
        for (column, token) in [("locator", &original.0), ("attempt_id", &original.1)] {
            rejected(db.execute(
                &format!("UPDATE radishmemory_source_vault_references SET {column}=?1 WHERE source_id=?2"),
                [token.as_str(), second.as_str()],
            ), ffi::SQLITE_CONSTRAINT_UNIQUE);
        }
        assert!(reference(&db, second) == other);
    }
    for column in ["locator", "attempt_id"] {
        rejected(
            db.execute(
                &format!(
                    "UPDATE radishmemory_source_vault_references SET {column}=?1 WHERE source_id=?2"
                ),
                [unused.as_str(), first.as_str()],
            ),
            ffi::SQLITE_CONSTRAINT_FOREIGNKEY,
        );
    }
    assert!(reference(&db, first) == original);
    assert_consistent(&db);
    drop(db);
    let reopened = fixture.open();
    assert_eq!(
        reopened
            .verify_library()
            .unwrap()
            .committed_objects_verified,
        before.len()
    );
    for source in std::iter::once(first).chain(second) {
        assert!(reopened.get_source(source).unwrap().is_some());
    }
    assert!(fixture.objects() == before);
}

#[derive(Clone, Copy)]
pub(super) enum Fault {
    ExtraCopy,
    MissingReference,
    Redirected,
}

impl Fault {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::ExtraCopy => "extra copy",
            Self::MissingReference => "missing reference",
            Self::Redirected => "redirected reference and attempt",
        }
    }

    pub(super) fn apply(self, fixture: &Fixture, original: &Path) -> PathBuf {
        let mut db = database(fixture);
        let first = fixture.first.source_id();
        let (locator, attempt) = reference(&db, first);
        assert!(original.ends_with(format!("{locator}.rmo")));
        let alternate = ObjectLocator::from_token(&"0".repeat(64)).unwrap();
        let other = original.with_file_name(format!("{}.rmo", alternate.token()));
        assert!(!other.exists());
        let remaining = match self {
            Self::ExtraCopy => {
                fs::copy(original, &other).unwrap();
                assert!(original.is_file());
                assert!(reference(&db, first) == (locator, attempt));
                other
            }
            Self::MissingReference => {
                assert_eq!(
                    db.execute(
                        "DELETE FROM radishmemory_source_vault_references WHERE source_id=?1",
                        [first.as_str()],
                    )
                    .unwrap(),
                    1
                );
                original.to_owned()
            }
            Self::Redirected => {
                // Keep the three-column SQL binding valid. The locator must
                // still match the metadata of this exact source version.
                let tx = db.transaction().unwrap();
                let values = [first.as_str(), alternate.token(), &attempt];
                assert_eq!(
                    tx.execute(
                        "DELETE FROM radishmemory_source_vault_references WHERE source_id=?1",
                        [first.as_str()],
                    )
                    .unwrap(),
                    1
                );
                assert_eq!(tx.execute(
                    "UPDATE radishmemory_source_vault_attempts SET locator=?2 WHERE source_id=?1 AND attempt_id=?3",
                    values,
                ).unwrap(), 1);
                assert_eq!(tx.execute(
                    "INSERT INTO radishmemory_source_vault_references(source_id, locator, attempt_id) VALUES(?1,?2,?3)",
                    values,
                ).unwrap(), 1);
                tx.commit().unwrap();
                fs::rename(original, &other).unwrap();
                other
            }
        };
        assert_consistent(&db);
        remaining
    }

    pub(super) fn check_failure(self, error: &ApplicationError) {
        match self {
            Self::ExtraCopy => assert_eq!(
                vault_code(error),
                Some(SourceVaultErrorCode::AttemptMismatch)
            ),
            Self::Redirected => assert_eq!(
                vault_code(error),
                Some(SourceVaultErrorCode::InvalidLocator)
            ),
            Self::MissingReference => assert!(matches!(
                error.vault_failure(),
                Some(VaultMaintenanceError::Database {
                    code: SqliteErrorCode::InvalidStoredData,
                    reason: Some(SqliteStorageReason::CaptureStateMismatch),
                    ..
                })
            )),
        }
    }
}
