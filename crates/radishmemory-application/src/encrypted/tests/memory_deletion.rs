use super::*;

fn seed_memory(fixture: &Fixture) {
    use radishmemory_core::SourceVault;
    use radishmemory_core::{
        ActorRef, ActorType, Decision, EvidenceRef, EvidenceType, MemoryDecision,
        MemoryDecisionParams, MemoryEventType, MemoryProposal, MemoryProposalParams, MemoryRecord,
        MemoryRecordParams, MemoryState, MemoryStateEvent, MemoryStateEventParams, MemoryStore,
        MemoryType, MemoryValue, ProposalOperation, TimePrecision, UnitInterval, ValidTime,
        ValidTimeMode,
    };
    let mut db =
        radishmemory_sqlite::SqliteDatabase::open(fixture.root.0.join("library.sqlite3")).unwrap();
    let source = db
        .load_source_artifact(&id(NS), fixture.first.source_id())
        .unwrap()
        .unwrap();
    let fragments = db
        .load_source_fragments(&id(NS), fixture.first.source_id())
        .unwrap()
        .unwrap();
    let p = source.params();
    let actor = ActorRef::new(ActorType::TestFixture, id("actor-synthetic"), None);
    let proposal = MemoryProposal::new(MemoryProposalParams {
        proposal_id: id("proposal-synthetic"),
        namespace_id: id(NS),
        operation: ProposalOperation::Create,
        memory_type: MemoryType::Preference,
        subject_ref: id("subject-synthetic"),
        proposed_content: MemoryValue::from_text(text("Synthetic confirmed preference")),
        source_fragment_refs: vec![fragments[0].params().fragment_id.clone()],
        target_memory_ids: vec![],
        observed_at: p.observed_at.clone(),
        valid_time: ValidTime::new(
            ValidTimeMode::OpenEnded,
            Some(p.observed_at.clone()),
            None,
            TimePrecision::Exact,
        )
        .unwrap(),
        confidence: UnitInterval::new(0.9).unwrap(),
        importance: UnitInterval::new(0.7).unwrap(),
        governance: p.governance.clone(),
        producer: p.producer.clone(),
        reason_code: text("synthetic-proposal"),
        proposed_at: p.created_at.clone(),
    })
    .unwrap();
    let decision = MemoryDecision::new(MemoryDecisionParams {
        decision_id: id("decision-synthetic"),
        namespace_id: id(NS),
        proposal_id: proposal.params().proposal_id.clone(),
        previous_decision_id: None,
        decision: Decision::Accept,
        decided_by: actor.clone(),
        authorization_basis: text("explicit-synthetic-acceptance"),
        reason_code: text("synthetic-accept"),
        reason_text: None,
        result_memory_id: Some(id("memory-synthetic")),
        decided_at: p.created_at.clone(),
    })
    .unwrap();
    let value = proposal.params();
    let memory = MemoryRecord::new(MemoryRecordParams {
        memory_id: id("memory-synthetic"),
        lineage_id: id("memory-lineage-synthetic"),
        version: Version::new(1).unwrap(),
        namespace_id: id(NS),
        memory_type: value.memory_type,
        subject_ref: value.subject_ref.clone(),
        content: value.proposed_content.clone(),
        source_fragment_refs: value.source_fragment_refs.clone(),
        origin_proposal_id: value.proposal_id.clone(),
        accepted_by_decision_id: decision.params().decision_id.clone(),
        observed_at: value.observed_at.clone(),
        valid_time: value.valid_time.clone(),
        confidence: value.confidence,
        importance: value.importance,
        governance: value.governance.clone(),
        current_state: MemoryState::Confirmed,
        last_state_event_id: id("event-synthetic"),
        supersedes_memory_ids: vec![],
        contradicts_memory_ids: vec![],
        content_digest: value.proposed_content.content_digest().clone(),
        created_at: p.created_at.clone(),
    })
    .unwrap();
    let event = MemoryStateEvent::new(MemoryStateEventParams {
        event_id: id("event-synthetic"),
        namespace_id: id(NS),
        memory_id: memory.params().memory_id.clone(),
        previous_event_id: None,
        event_type: MemoryEventType::Confirmed,
        from_state: None,
        cause_ref: EvidenceRef::new(
            EvidenceType::MemoryDecision,
            decision.params().decision_id.clone(),
        ),
        related_memory_ids: vec![],
        actor,
        reason_code: text("synthetic-confirmed"),
        effective_at: None,
        occurred_at: p.created_at.clone(),
    })
    .unwrap();
    db.store_memory_proposal(&proposal).unwrap();
    db.store_memory_decision(&decision).unwrap();
    db.materialize_accepted_memory(&memory, &event, &[])
        .unwrap();
}

fn prepare_lineages() -> (
    Fixture,
    Library,
    DeleteRequest,
    FileCaptureReceipt,
    FileCaptureReceipt,
) {
    let fixture = Fixture::legacy();
    seed_memory(&fixture);
    fixture.location().initialize_key().unwrap();
    fixture.location().migrate_bodies().unwrap();
    let mut library = fixture
        .location()
        .open(Runtime {
            next: fixture.runtime.next,
            fail_clock: false,
        })
        .unwrap();
    let input = fixture.root.0.join("synthetic.md");
    fs::write(&input, UPDATED).unwrap();
    let read = FileReadRequest::new(&input, vec![fixture.root.0.clone()]).unwrap();
    let update = library
        .prepare_update_source(fixture.first.lineage_id(), &read)
        .unwrap();
    let updated = library.capture_source(&update).unwrap();
    let other = library.prepare_import_new_source(&read).unwrap();
    let other = library.capture_source(&other).unwrap();
    let request = library
        .prepare_source_lineage_deletion(fixture.first.lineage_id())
        .unwrap();
    assert_eq!(request.params().target_refs.len(), 3);
    assert!(request.params().target_refs.contains(&ObjectRef::new(
        CanonicalObjectType::MemoryRecord,
        id("memory-synthetic")
    )));
    (fixture, library, request, updated, other)
}

#[test]
fn lineage_deletion_includes_confirmed_memory_and_all_versions_but_keeps_other_lineages() {
    let (fixture, mut library, request, _, other) = prepare_lineages();
    let evidence = library.execute_source_lineage_deletion(&request).unwrap();
    assert!(
        evidence
            .params()
            .component_results
            .iter()
            .all(|result| result.params().status == ComponentStatus::Succeeded)
    );
    assert_eq!(
        fixture.scalar(
            "SELECT count(*) FROM radishmemory_memory_records WHERE deletion_state='active'"
        ),
        0
    );
    assert_eq!(
        fixture.scalar("SELECT count(*) FROM radishmemory_memory_current_projection"),
        0
    );
    assert!(
        library
            .list_source_versions(fixture.first.lineage_id())
            .unwrap()
            .is_empty()
    );
    assert!(library.get_source(other.source_id()).unwrap().is_some());
    assert_eq!(
        library.rebuild_recall().unwrap().committed_objects_verified,
        1
    );
    assert_eq!(library.list_sources(0, 20).unwrap().len(), 1);
}

fn referenced_path(fixture: &Fixture, receipt: &FileCaptureReceipt) -> PathBuf {
    let db = Connection::open(fixture.root.0.join("library.sqlite3")).unwrap();
    let locator: String = db
        .query_row(
            "SELECT locator FROM radishmemory_source_vault_references WHERE source_id=?1",
            [receipt.source_id().as_str()],
            |row| row.get(0),
        )
        .unwrap();
    fixture
        .root
        .0
        .join("source-objects-v1")
        .join(format!("{locator}.rmo"))
}

pub(super) fn check_receipt(
    root: &Directory,
    request: &DeleteRequest,
    evidence: &crate::DeletionEvidence,
) {
    use radishmemory_core::{ComponentOutcome, DeletionComponentType, DigestProfile};
    let params = evidence.params();
    assert_eq!(
        params.overall_status,
        crate::DeletionOverallStatus::Completed
    );
    assert_eq!(params.delete_request_id, request.params().delete_request_id);
    assert_eq!(
        params.evidence_digest.profile(),
        DigestProfile::DeletionEvidenceV2
    );
    evidence.verify_digest().unwrap();
    assert_eq!(params.component_results.len(), 10);
    assert_eq!(request.params().planned_components.len(), 10);
    let db = Connection::open_with_flags(
        root.0.join("library.sqlite3"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    assert_eq!(
        params
            .component_results
            .iter()
            .filter(|result| {
                result.params().component_type == DeletionComponentType::SourceBody
            })
            .count(),
        1
    );
    let expected = u64::try_from(request.params().target_refs.len()).unwrap();
    for plan in &request.params().planned_components {
        let result = params
            .component_results
            .iter()
            .map(|c| c.params())
            .find(|r| &r.component_key == plan.component_key())
            .expect("missing component");
        assert_eq!(result.component_type, plan.component_type());
        assert_eq!(result.required_action, plan.required_action());
        assert_eq!(&result.target_ref, plan.target_ref());
        assert_eq!(result.target_count, plan.target_count());
        assert_eq!(result.target_count, expected);
        assert_eq!(result.processed_count, expected);
        assert_eq!(result.status, ComponentStatus::Succeeded);
        let matches: i64 = db.query_row(
            "SELECT count(*) FROM radishmemory_deletion_execution_results
             WHERE delete_request_id=?1 AND component_key=?2 AND status='succeeded'
               AND attempt_ordinal=(SELECT max(attempt_ordinal) FROM radishmemory_deletion_execution_attempts WHERE delete_request_id=?1)
               AND outcome=?3 AND verification_method=?4 AND processed_count=?5",
            rusqlite::params![params.delete_request_id.as_str(), result.component_key.as_str(),
                result.outcome.as_str(), result.verification_method.as_str(), i64::try_from(result.processed_count).unwrap()],
            |row| row.get(0),
        ).unwrap();
        assert_eq!(matches, 1, "{:?}", result.component_type);
        if result.component_type == DeletionComponentType::SourceBody {
            assert_eq!(result.outcome, ComponentOutcome::Deleted);
            assert_eq!(
                result.verification_method.as_str(),
                "source-vault-authenticated-absence-v1"
            );
        }
    }
}

#[test]
fn interrupted_lineage_deletion_reconciles_objects_and_all_receipt_components() {
    let (fixture, mut library, request, updated, other) = prepare_lineages();
    assert_eq!(updated.content_digest(), other.content_digest());
    assert_ne!(updated.source_id(), other.source_id());
    assert_ne!(updated.lineage_id(), other.lineage_id());
    let survivor = library.get_source(other.source_id()).unwrap().unwrap();
    let target = library.get_source(updated.source_id()).unwrap().unwrap();
    assert_eq!(survivor.params().governance, fixture.config.governance);
    assert_eq!(target.params().governance, fixture.config.governance);
    let retained = referenced_path(&fixture, &other);
    let bytes = fs::read(&retained).unwrap();
    let targets = [&fixture.first, &updated];
    for receipt in targets {
        let path = referenced_path(&fixture, receipt);
        assert!(path != retained && fs::read(path).unwrap() != bytes);
        assert!(request.params().target_refs.contains(&ObjectRef::new(
            CanonicalObjectType::SourceArtifact,
            receipt.source_id().clone()
        )));
    }
    let confirm_retirement = || {
        assert_eq!(
            fixture.scalar("SELECT count(*) FROM radishmemory_source_vault_references"),
            1
        );
        assert!(referenced_path(&fixture, &other) == retained);
        let objects = fixture.objects();
        assert_eq!(objects.len(), 1);
        assert!(objects[0].0 == retained && objects[0].1 == bytes);
        assert_eq!(
            fs::read_dir(fixture.root.0.join("source-staging-v1"))
                .unwrap()
                .count(),
            0
        );
        let db = Connection::open(fixture.root.0.join("library.sqlite3")).unwrap();
        for receipt in targets {
            let deleted: i64 = db
                .query_row(
                    "SELECT count(*) FROM radishmemory_source_vault_deletions
                 WHERE source_id=?1 AND delete_request_id=?2 AND state='deleted'",
                    [
                        receipt.source_id().as_str(),
                        request.params().delete_request_id.as_str(),
                    ],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(deleted, 1);
        }
    };

    fixture.provider.interrupt_next_deletion_after_execution();
    let error = library
        .execute_source_lineage_deletion(&request)
        .unwrap_err();
    assert_redacted(&error, &fixture.root);
    let (runtime, location) = library.close();
    confirm_retirement();
    assert_eq!(
        fixture.scalar("SELECT count(*) FROM radishmemory_deletion_evidence"),
        0
    );
    assert_eq!(
        fixture.scalar("SELECT count(*) FROM radishmemory_deletion_execution_results"),
        10
    );

    let mut library = location.open(runtime).unwrap();
    let pending = library.unfinished_delete_requests().unwrap();
    assert_eq!(pending, std::slice::from_ref(&request));
    let evidence = library
        .execute_source_lineage_deletion(&pending[0])
        .unwrap();
    check_receipt(&fixture.root, &request, &evidence);
    let attempts = fixture.scalar("SELECT count(*) FROM radishmemory_deletion_execution_attempts");
    let (runtime, location) = library.close();
    let mut reopened = location.open(runtime).unwrap();
    assert!(reopened.unfinished_delete_requests().unwrap().is_empty());
    assert_eq!(
        reopened
            .get_deletion_evidence(&evidence.params().deletion_evidence_id)
            .unwrap()
            .as_ref(),
        Some(&evidence)
    );
    assert_eq!(
        reopened.execute_source_lineage_deletion(&request).unwrap(),
        evidence
    );
    assert_eq!(
        fixture.scalar("SELECT count(*) FROM radishmemory_deletion_execution_attempts"),
        attempts
    );
    assert_eq!(
        fixture.scalar("SELECT count(*) FROM radishmemory_deletion_evidence"),
        1
    );
    let report = reopened.rebuild_recall().unwrap();
    assert_eq!(report.deleted_objects, 2);
    assert_eq!(report.committed_objects_verified, 1);
    confirm_retirement();
    for receipt in targets {
        assert!(reopened.get_source(receipt.source_id()).unwrap().is_none());
    }
    assert_eq!(
        reopened.get_source(other.source_id()).unwrap(),
        Some(survivor)
    );
    assert_eq!(
        fixture.scalar("SELECT count(*) FROM radishmemory_memory_current_projection"),
        0
    );
    assert_eq!(
        fixture.scalar("SELECT count(*) FROM radishmemory_recall_fts"),
        1
    );
    let hits = reopened
        .search_sources(text("needle"), 10, [Sensitivity::Personal])
        .unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].source_id(), other.source_id());
}
