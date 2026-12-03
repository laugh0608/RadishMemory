use super::*;
use radishmemory_core::{
    ActorRef, ActorType, ComponentStatus, DeleteRequestParams, DeletionComponentType,
    DeletionEvidenceParams, DeletionOverallStatus, EvidenceRef, EvidenceType, ObjectRef,
    ProducerRef, ProducerType, RequestedGuarantee, build_local_purge_targets,
};

fn setup() -> (EncryptedCaptureDatabase, SourceCapture, DeleteRequest) {
    let mut connection = Connection::open_in_memory().unwrap();
    crate::configure_connection(&connection).unwrap();
    let tx = connection.transaction().unwrap();
    migration::apply_pending(&tx, 0, 9).unwrap();
    migration::upgrade_evidence(&tx, 9).unwrap();
    tx.execute("INSERT INTO radishmemory_source_vault_key_profile VALUES(1,'namespace-commit-1','device-synthetic','provider-synthetic','key_ready')",[]).unwrap();
    tx.execute(
        "INSERT INTO radishmemory_source_vault_migration VALUES(1,'objects_ready')",
        [],
    )
    .unwrap();
    tx.commit().unwrap();
    let mut db = EncryptedCaptureDatabase {
        connection,
        namespace: "namespace-commit-1".into(),
        version: 9,
    };
    let req = crate::source_capture::tests::capture(
        "source-commit-1",
        "fragment-commit-1",
        1,
        "Synthetic deletion body",
        "2026-09-26T00:00:00Z",
    );
    db.prepare_capture(&req, &"a".repeat(64), &"b".repeat(64))
        .unwrap();
    db.commit_capture(&req, &[]).unwrap();
    let target = vec![ObjectRef::new(
        CanonicalObjectType::SourceArtifact,
        req.source().params().source_id.clone(),
    )];
    let request = DeleteRequest::new(DeleteRequestParams {
        delete_request_id: source_store::identifier("delete-synthetic".into()).unwrap(),
        namespace_id: req.source().params().namespace_id.clone(),
        requested_by: ActorRef::new(
            ActorType::TestFixture,
            source_store::identifier("actor-synthetic".into()).unwrap(),
            None,
        ),
        authorization_basis: source_store::non_empty_text(
            "Synthetic explicit authorization".into(),
        )
        .unwrap(),
        requested_guarantee: RequestedGuarantee::LocalPurge,
        device_id: source_store::identifier("device-synthetic".into()).unwrap(),
        planned_components: build_local_purge_targets(&target).unwrap(),
        target_refs: target,
        reason_code: source_store::non_empty_text("synthetic-purge".into()).unwrap(),
        requested_at: req.source().params().created_at.clone(),
    })
    .unwrap();
    (db, req, request)
}
fn fail_commit(c: &Connection) -> Result<()> {
    c.execute_batch("PRAGMA defer_foreign_keys=ON; INSERT INTO radishmemory_fragment_heading_path VALUES('missing-fragment',0,'Synthetic heading')").map_err(SqliteError::storage)
}

#[test]
fn real_commit_failures_preserve_reference_and_retirement_checkpoints() {
    let (mut db, capture, request) = setup();
    let sources = vec![capture.source().clone()];
    let err = db
        .begin_with_check(&request, &sources, fail_commit)
        .unwrap_err();
    assert_eq!(
        err.sqlite_extended_code(),
        Some(rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY)
    );
    assert_eq!(db.version, 9);
    assert_eq!(
        db.connection
            .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
            .unwrap(),
        9
    );
    db.reference("source-commit-1").unwrap();
    db.verify_facts(&sources).unwrap();
    db.begin_object_deletion(&request, &sources).unwrap();
    assert!(db.reference("source-commit-1").is_err());
    let err = db
        .finish_with_check(&request, "source-commit-1", fail_commit)
        .unwrap_err();
    assert_eq!(
        err.sqlite_extended_code(),
        Some(rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY)
    );
    assert_eq!(
        db.deletion_objects(&request).unwrap()[0].state,
        CaptureObjectState::Deleting
    );
    db.finish_object_retirement(&request, "source-commit-1")
        .unwrap();
    assert_eq!(
        db.deletion_objects(&request).unwrap()[0].state,
        CaptureObjectState::Deleted
    );
}

#[test]
fn actual_component_failure_is_reported_and_retry_does_not_reopen_recall() {
    let (mut db, capture, request) = setup();
    let execution = LocalDeletionExecution::new(
        capture.source().params().created_at.clone(),
        EvidenceRef::new(
            EvidenceType::PolicyBasis,
            source_store::identifier("policy-synthetic".into()).unwrap(),
        ),
    )
    .unwrap();
    db.begin_object_deletion(&request, &[capture.source().clone()])
        .unwrap();
    assert!(db.execute_object_deletion(&request, &execution).is_err());
    db.finish_object_retirement(&request, "source-commit-1")
        .unwrap();
    db.connection.execute_batch("CREATE TEMP TRIGGER fail_metadata BEFORE UPDATE OF title ON radishmemory_source_artifacts BEGIN SELECT RAISE(ABORT,'synthetic component failure'); END").unwrap();
    let results = db.execute_object_deletion(&request, &execution).unwrap();
    assert_eq!(
        results
            .iter()
            .find(|r| r.params().component_type == DeletionComponentType::SourceMetadata)
            .unwrap()
            .params()
            .status,
        ComponentStatus::Failed
    );
    assert_eq!(
        db.connection
            .query_row(
                "SELECT deletion_state FROM radishmemory_source_artifacts",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
        "failed"
    );
    db.verify_facts(&[]).unwrap();
    db.connection
        .execute_batch("DROP TRIGGER fail_metadata")
        .unwrap();
    assert!(
        db.execute_object_deletion(&request, &execution)
            .unwrap()
            .iter()
            .all(|r| r.params().status == ComponentStatus::Succeeded)
    );
    db.verify_facts(&[]).unwrap();
}

#[test]
fn evidence_commit_failure_preserves_the_executed_request_for_retry() {
    let (mut db, capture, request) = setup();
    let at = capture.source().params().created_at.clone();
    let execution = LocalDeletionExecution::new(
        at.clone(),
        EvidenceRef::new(
            EvidenceType::PolicyBasis,
            source_store::identifier("policy-synthetic".into()).unwrap(),
        ),
    )
    .unwrap();
    db.begin_object_deletion(&request, &[capture.source().clone()])
        .unwrap();
    db.finish_object_retirement(&request, "source-commit-1")
        .unwrap();
    let results = db.execute_object_deletion(&request, &execution).unwrap();
    assert_eq!(results.len(), 10);
    assert!(
        results
            .iter()
            .all(|result| result.params().status == ComponentStatus::Succeeded)
    );
    let evidence_id = source_store::identifier("evidence-synthetic".into()).unwrap();
    let evidence = DeletionEvidence::seal(DeletionEvidenceParams {
        deletion_evidence_id: evidence_id.clone(),
        delete_request_id: request.params().delete_request_id.clone(),
        previous_evidence_id: None,
        namespace_id: request.params().namespace_id.clone(),
        device_id: request.params().device_id.clone(),
        overall_status: DeletionOverallStatus::Completed,
        component_results: results,
        started_at: at.clone(),
        finished_at: Some(at),
        verified_by: ProducerRef::new(
            ProducerType::TestFixture,
            source_store::identifier("verifier-synthetic".into()).unwrap(),
            source_store::non_empty_text("1".into()).unwrap(),
        ),
        evidence_digest: (),
    })
    .unwrap();

    // The connection-local trigger lets the receipt insert and read-back run.
    // Its deferred foreign key makes SQLite reject the commit itself.
    db.connection
        .execute_batch(
            "CREATE TEMP TABLE evidence_parent (id INTEGER PRIMARY KEY);
             CREATE TEMP TABLE evidence_commit_guard (
                 parent_id INTEGER REFERENCES evidence_parent(id) DEFERRABLE INITIALLY DEFERRED
             );
             CREATE TEMP TRIGGER fail_evidence_commit AFTER INSERT ON main.radishmemory_deletion_evidence
             BEGIN
                 INSERT INTO evidence_commit_guard VALUES (1);
             END;",
        )
        .unwrap();
    let error = db.store_object_deletion_evidence(&evidence).unwrap_err();
    assert_eq!(
        error.sqlite_extended_code(),
        Some(rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY)
    );
    assert_eq!(
        db.load_object_deletion_evidence(&evidence_id).unwrap(),
        None
    );
    assert_eq!(
        deletion_store::load_request(
            &db.connection,
            &request.params().namespace_id,
            &request.params().delete_request_id,
        )
        .unwrap(),
        Some(request.clone())
    );
    assert_eq!(
        db.deletion_objects(&request).unwrap()[0].state,
        CaptureObjectState::Deleted
    );
    db.verify_facts(&[]).unwrap();

    db.connection
        .execute_batch("DROP TRIGGER fail_evidence_commit")
        .unwrap();
    db.store_object_deletion_evidence(&evidence).unwrap();
    assert_eq!(
        db.load_object_deletion_evidence(&evidence_id).unwrap(),
        Some(evidence)
    );
    let counts: (i64, i64, i64) = db
        .connection
        .query_row(
            "SELECT (SELECT count(*) FROM radishmemory_deletion_execution_attempts),
                (SELECT count(*) FROM radishmemory_deletion_execution_results),
                (SELECT count(*) FROM radishmemory_deletion_evidence)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(counts, (1, 10, 1));
}

#[test]
fn legacy_adoption_commit_failure_preserves_original_request_and_references() {
    let (mut db, _, request) = setup();
    let tx = db.connection.transaction().unwrap();
    let closure = deletion_store::build_execution_closure(&tx, &request).unwrap();
    deletion_store::insert_request(&tx, &request, &closure).unwrap();
    deletion_store::close_targets_to_recall(&tx, &request, &closure).unwrap();
    tx.commit().unwrap();
    let err = db.begin_with_check(&request, &[], fail_commit).unwrap_err();
    assert_eq!(
        err.sqlite_extended_code(),
        Some(rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY)
    );
    assert_eq!(db.version, 9);
    assert_eq!(
        db.connection
            .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
            .unwrap(),
        9
    );
    db.reference("source-commit-1").unwrap();
    db.verify_facts(&[]).unwrap();
    assert_eq!(
        deletion_store::load_request(
            &db.connection,
            &request.params().namespace_id,
            &request.params().delete_request_id
        )
        .unwrap(),
        Some(request.clone())
    );
    db.begin_object_deletion(&request, &[]).unwrap();
    assert_eq!(db.version, 12);
    assert!(db.reference("source-commit-1").is_err());
    assert_eq!(
        db.deletion_objects(&request).unwrap()[0].state,
        CaptureObjectState::Deleting
    );
}
