//! SF02: identical content must not determine identity, visibility or purge scope.
use super::*;
use crate::{ApplicationErrorReason, FileCaptureOutcome, SourceMatchKind};
use radishmemory_core::{
    DeletionState, EgressPolicy, Governance, RetentionMode, RetentionRule,
    Sensitivity::{Personal, Restricted, Sensitive},
    compute_exact_bytes_digest,
};

const BOTH: [Sensitivity; 2] = [Personal, Restricted];

fn expires_at() -> Timestamp {
    Timestamp::parse("2026-10-02T00:00:00Z").unwrap()
}

fn restricted_config() -> LocalLibraryConfig {
    let local = config();
    let governance = Governance::new(
        Restricted,
        EgressPolicy::LocalOnly,
        RetentionRule::new(RetentionMode::UntilTime, Some(expires_at()), None).unwrap(),
        DeletionState::Active,
        id("policy-synthetic-restricted"),
    )
    .unwrap();
    LocalLibraryConfig::new(
        local.namespace_id,
        governance,
        local.source_producer,
        local.segmenter,
        local.deletion,
    )
    .unwrap()
}

fn import(
    library: &mut Library,
    root: &Directory,
    name: &str,
    policy: &Governance,
) -> SourceCapture {
    let path = root.0.join(name);
    fs::write(&path, BODY).unwrap();
    let input = FileReadRequest::new(&path, vec![root.0.clone()]).unwrap();
    let capture = library.prepare_import_new_source(&input).unwrap();
    let source = capture.source().params();
    assert_eq!(&source.governance, policy);
    assert_eq!(capture.fragments().len(), 1);
    assert_eq!(&capture.fragments()[0].params().governance, policy);
    let receipt = library.capture_source(&capture).unwrap();
    assert_eq!(receipt.outcome(), FileCaptureOutcome::Created);
    assert!(receipt.source_id() == &source.source_id && receipt.lineage_id() == &source.lineage_id);
    assert!(receipt.namespace_id() == &id(NS));
    assert_eq!(receipt.version().get(), 1);
    assert_eq!(receipt.content_length(), BODY.len() as u64);
    assert!(receipt.content_digest() == &compute_exact_bytes_digest(BODY.as_bytes()));
    fs::remove_file(path).unwrap();
    capture
}

// Keep the namespace, device, provider and ID sequence. Only the second
// import uses an explicit synthetic policy. All checks reopen under defaults.
fn captured_pair() -> (Directory, Library, [SourceCapture; 2]) {
    let root = Directory::new();
    let provider = SyntheticLibraryProvider::default();
    let location = |cfg| Location::with_provider(&root.0, cfg, provider.clone()).unwrap();
    let initial = location(config());
    initial.initialize_key().unwrap();
    assert_eq!(initial.migrate_bodies().unwrap().objects_verified, 0);
    let mut library = initial.open(Runtime::default()).unwrap();
    let local = config().governance;
    assert_eq!(local.sensitivity(), Personal);
    assert_eq!(local.retention().mode(), RetentionMode::UntilDeleted);
    assert_eq!(local.egress_policy(), EgressPolicy::LocalOnly);
    let a = import(&mut library, &root, "first.md", &local);
    let (runtime, initial) = library.close();
    let restricted = restricted_config();
    assert!(local.policy_basis() != restricted.governance.policy_basis());
    let mut library = location(restricted.clone()).open(runtime).unwrap();
    let b = import(&mut library, &root, "second.md", &restricted.governance);
    let (runtime, _) = library.close();
    let library = initial.open(runtime).unwrap();
    assert_eq!(provider.key_creations(), 1);
    let (first, second) = (a.source().params(), b.source().params());
    assert!(first.content_digest == second.content_digest && first.content == second.content);
    assert!(first.source_id != second.source_id && first.lineage_id != second.lineage_id);
    assert!(a.origin_binding_id() != b.origin_binding_id());
    assert!(a.fragments()[0].params().fragment_id != b.fragments()[0].params().fragment_id);
    let pair = [a, b];
    let report = library.verify_library().unwrap();
    assert!(!report.derivations_rebuilt);
    assert_eq!(
        (report.committed_objects_verified, report.pending_captures),
        (2, 0)
    );
    check_stored(&library, &pair, [true, true]);
    (root, library, pair)
}

// Read the canonical objects independently of the search and citation filters.
fn check_stored(library: &Library, pair: &[SourceCapture; 2], present: [bool; 2]) {
    for (i, capture) in pair.iter().enumerate() {
        let source = capture.source();
        let key = &source.params().source_id;
        let original = library.get_source(key).unwrap();
        assert!(original.as_ref() == present[i].then_some(source));
        let fragments = library
            .with_reader(ApplicationOperation::GetSource, |reader| {
                Ok(reader.load_source_fragments(&id(NS), key).unwrap())
            })
            .unwrap();
        assert!(fragments.as_deref() == present[i].then_some(capture.fragments()));
    }
}

// Compare each result against its original capture. Content and digest alone
// are identical, and rank order is deliberately not part of the assertion.
fn check_selection<R: ApplicationRuntime>(
    library: &mut EncryptedLibrary<R, SyntheticLibraryProvider>,
    pair: &[SourceCapture; 2],
    allowed: &[Sensitivity],
    visible: [bool; 2],
) {
    let hits = library
        .search_sources(text("needle"), pair.len(), allowed.iter().copied())
        .unwrap();
    if allowed.len() == 1 {
        let first = library
            .search_sources(text("needle"), 1, allowed.iter().copied())
            .unwrap();
        assert!(first == hits);
    }
    let citations = pair
        .each_ref()
        .map(|capture| Citation::for_fragment(&capture.fragments()[0]));
    let resolved = library
        .resolve_source_citations(&citations, allowed)
        .unwrap();
    assert_eq!(hits.len(), visible.iter().filter(|v| **v).count());
    assert_eq!(resolved.len(), pair.len());
    for (i, capture) in pair.iter().enumerate() {
        let source = capture.source();
        let params = source.params();
        let hit = hits.iter().find(|hit| hit.source_id() == &params.source_id);
        assert_eq!(hit.is_some(), visible[i]);
        assert_eq!(resolved[i].is_some(), visible[i]);
        if let Some(hit) = hit {
            assert!(hit.citation() == &citations[i]);
            assert!(hit.lineage_id() == &params.lineage_id && hit.version() == params.version);
            assert_eq!(hit.match_kind(), SourceMatchKind::Body);
            assert!(hit.content().as_str() == BODY);
            let evidence = resolved[i].as_ref().unwrap();
            assert!(&evidence.result == hit && &evidence.original == source);
            assert!(
                evidence.versions == [SourceVersionSummary::from_source(source, true).unwrap()]
            );
        }
    }
}

fn check_permissions(library: &mut Library, pair: &[SourceCapture; 2], [a, b]: [bool; 2]) {
    check_selection(library, pair, &BOTH, [a, b]);
    check_selection(library, pair, &[Personal], [a, false]);
    check_selection(library, pair, &[Restricted], [false, b]);
    check_selection(library, pair, &[Sensitive], [false, false]);
}

#[test]
fn same_bytes_keep_distinct_search_results_and_citations() {
    let (_root, mut library, pair) = captured_pair();
    check_permissions(&mut library, &pair, [true, true]);
    let error = library.search_sources(text("needle"), 1, []).unwrap_err();
    assert_eq!(error.operation(), ApplicationOperation::SearchSources);
    assert_eq!(error.reason(), ApplicationErrorReason::CanonicalInvariant);
    let citations = pair
        .each_ref()
        .map(|capture| Citation::for_fragment(&capture.fragments()[0]));
    let Err(error) = library.resolve_source_citations(&citations, &[]) else {
        panic!("empty sensitivity selection must be rejected");
    };
    assert_eq!(error.reason(), ApplicationErrorReason::InvalidCitationBatch);
}

struct AtExpiry;

impl ApplicationRuntime for AtExpiry {
    type Error = io::Error;

    fn next_identifier(&mut self, _: ApplicationIdentifierKind) -> Result<Identifier, Self::Error> {
        panic!("read-only time comparison must not allocate identifiers")
    }

    fn now(&mut self) -> Result<Timestamp, Self::Error> {
        Ok(expires_at())
    }
}

#[test]
fn expiry_only_hides_the_time_limited_source() {
    let (_root, mut library, pair) = captured_pair();
    check_selection(&mut library, &pair, &BOTH, [true, true]);
    let (_, location) = library.close();
    let mut later = location.open(AtExpiry).unwrap();
    check_selection(&mut later, &pair, &BOTH, [true, false]);
    check_selection(&mut later, &pair, &[Restricted], [false, false]);
    let report = later.verify_library().unwrap();
    assert_eq!(
        (report.committed_objects_verified, report.deleted_objects),
        (2, 0)
    );
    assert_eq!(report.deletion_pending_objects, 0);
}

// Pair the actual file with its persisted reference. A directory count alone
// would not detect swapped entries or a rewritten survivor.
#[derive(PartialEq, Eq)]
struct Object {
    locator: String,
    attempt: String,
    envelope: Vec<u8>,
}

fn database(root: &Directory) -> Connection {
    Connection::open_with_flags(
        root.0.join("library.sqlite3"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap()
}

fn object(root: &Directory, capture: &SourceCapture) -> Object {
    let db = database(root);
    let (locator, attempt) = locators::reference(&db, &capture.source().params().source_id);
    let path = root
        .0
        .join("source-objects-v1")
        .join(format!("{locator}.rmo"));
    Object {
        locator,
        attempt,
        envelope: fs::read(path).unwrap(),
    }
}

fn inventory(root: &Directory, expected: usize) {
    let db = database(root);
    let count: i64 = db
        .query_row(
            "SELECT count(*) FROM radishmemory_source_vault_references",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, i64::try_from(expected).unwrap());
    assert_eq!(
        fs::read_dir(root.0.join("source-objects-v1"))
            .unwrap()
            .count(),
        expected
    );
    assert_eq!(
        fs::read_dir(root.0.join("source-staging-v1"))
            .unwrap()
            .count(),
        0
    );
}

fn check_deletion(remove: usize) {
    let (root, mut library, pair) = captured_pair();
    let keep = 1 - remove;
    let target = pair[remove].source().params();
    let retained = pair[keep].source().params();
    inventory(&root, 2);
    let objects = pair.each_ref().map(|capture| object(&root, capture));
    assert!(objects[0].locator != objects[1].locator);
    assert!(objects[0].attempt != objects[1].attempt);
    assert!(objects[0].envelope != objects[1].envelope);

    let request = library
        .prepare_source_lineage_deletion(&target.lineage_id)
        .unwrap();
    let only = ObjectRef::new(
        CanonicalObjectType::SourceArtifact,
        target.source_id.clone(),
    );
    assert_eq!(request.params().target_refs, std::slice::from_ref(&only));
    let binding = radishmemory_core::DeletionTargetRef::Object(only);
    for component in &request.params().planned_components {
        assert_eq!(component.target_ref(), &binding);
        assert_eq!(component.target_count(), 1);
    }
    let evidence = library.execute_source_lineage_deletion(&request).unwrap();
    memory_deletion::check_receipt(&root, &request, &evidence);

    let confirm = |library: &mut Library| {
        inventory(&root, 1);
        assert!(object(&root, &pair[keep]) == objects[keep]);
        let db = database(&root);
        let (total, matching): (i64, i64) = db.query_row(
            "SELECT count(*), count(*) FILTER (WHERE source_id=?1 AND delete_request_id=?2 AND state='deleted')
             FROM radishmemory_source_vault_deletions",
            [target.source_id.as_str(), request.params().delete_request_id.as_str()],
            |row| Ok((row.get(0)?,row.get(1)?)),
        ).unwrap();
        assert_eq!((total, matching), (1, 1));
        drop(db);
        let present = [keep == 0, keep == 1];
        check_stored(library, &pair, present);
        assert!(
            library
                .list_source_versions(&target.lineage_id)
                .unwrap()
                .is_empty()
        );
        let catalog = library.list_sources(0, 10).unwrap();
        assert_eq!(catalog.len(), 1);
        assert!(catalog[0].current_source_id() == &retained.source_id);
        assert_eq!(catalog[0].governance(), &retained.governance);
        check_permissions(library, &pair, present);
    };
    confirm(&mut library);
    let (runtime, location) = library.close();
    let mut reopened = location.open(runtime).unwrap();
    let report = reopened.rebuild_recall().unwrap();
    assert!(report.derivations_rebuilt);
    assert_eq!(report.deletion_pending_objects, 0);
    assert_eq!(
        (report.deleted_objects, report.committed_objects_verified),
        (1, 1)
    );
    assert!(reopened.unfinished_delete_requests().unwrap().is_empty());
    assert!(
        reopened
            .get_delete_request(&request.params().delete_request_id)
            .unwrap()
            .as_ref()
            == Some(&request)
    );
    let saved = reopened
        .get_deletion_evidence(&evidence.params().deletion_evidence_id)
        .unwrap()
        .unwrap();
    assert!(saved == evidence);
    memory_deletion::check_receipt(&root, &request, &saved);
    confirm(&mut reopened);
}

#[test]
fn deleting_personal_keeps_the_restricted_copy() {
    check_deletion(0);
}

#[test]
fn deleting_restricted_keeps_the_personal_copy() {
    check_deletion(1);
}
