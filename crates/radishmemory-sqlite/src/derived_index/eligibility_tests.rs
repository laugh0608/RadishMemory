//! Q05: observe the real temporary table and the rows returned by MATCH.
//! No query, text or score is retained. Only the synthetic search under test opts in.
use std::cell::RefCell;

use radishmemory_core::{
    DeletionState, EgressPolicy, Governance, Identifier, LocalSearchRequest, MediaType,
    NonEmptyText, ProducerRef, ProducerType, RetentionMode, RetentionRule,
    Sensitivity::{self, Personal, Restricted, Sensitive},
    SourceCaptureStore, SourceKind,
    SourceSearchMode::{self, Exact, PartialIfEmpty},
    SourceSearchScope, TextSourceCapturePlan, Timestamp, Version,
};
use rusqlite::Connection;

use super::{RecallKey, SOURCE_FRAGMENT_KIND, SourceMatchKind, SourceSearchMatch};
use crate::{RecallProfile, SqliteDatabase};

#[path = "../../tests/support/visibility.rs"]
mod visibility;
use visibility::{NOW, QUERY, SOURCES};

#[derive(Debug, PartialEq)]
enum Step {
    Eligible(Vec<RecallKey>),
    Matched(Vec<RecallKey>),
}

thread_local! {
    static TRACE: RefCell<Option<Vec<Step>>> = const { RefCell::new(None) };
}

fn eligible_rows(connection: &Connection) -> Vec<RecallKey> {
    connection
        .prepare(
            "SELECT object_kind, object_id FROM temp.radishmemory_search_eligible
         ORDER BY object_kind, object_id",
        )
        .unwrap()
        .query_map([], |row| {
            Ok(RecallKey {
                object_kind: row.get(0)?,
                object_id: row.get(1)?,
            })
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

pub(super) fn record_eligibility(connection: &Connection) {
    TRACE.with_borrow_mut(|trace| {
        if let Some(steps) = trace {
            steps.push(Step::Eligible(eligible_rows(connection)));
        }
    });
}

pub(super) fn record_matches(keys: &[RecallKey]) {
    TRACE.with_borrow_mut(|trace| {
        if let Some(steps) = trace {
            // Compare membership including duplicates, independently of SQLite's BM25 order.
            let mut keys = keys.to_vec();
            keys.sort();
            steps.push(Step::Matched(keys));
        }
    });
}

fn id(value: &str) -> Identifier {
    Identifier::new(value).unwrap()
}

fn text(value: &str) -> NonEmptyText {
    NonEmptyText::new(value).unwrap()
}

fn database() -> SqliteDatabase {
    let mut db = SqliteDatabase::initialize(Connection::open_in_memory().unwrap()).unwrap();
    for (name, namespace, sensitivity, time, body) in SOURCES {
        let title = match name {
            "restricted" | "below-threshold" => Some(text("合演 白桦")),
            "tight" => Some(text("合演")),
            _ => None,
        };
        let plan = TextSourceCapturePlan {
            namespace_id: id(namespace),
            origin_binding_id: id(&format!("origin-binding-{name}")),
            source_id: id(&format!("source-{name}")),
            lineage_id: id(&format!("lineage-{name}")),
            fragment_id: id(name),
            version: Version::new(1).unwrap(),
            supersedes_source_ids: vec![],
            observed_at: Timestamp::parse(time).unwrap(),
            captured_at: Timestamp::parse(time).unwrap(),
            governance: Governance::new(
                sensitivity,
                EgressPolicy::LocalOnly,
                RetentionRule::new(RetentionMode::UntilDeleted, None, None).unwrap(),
                DeletionState::Active,
                id("local-only"),
            )
            .unwrap(),
            source_producer: ProducerRef::new(ProducerType::TestFixture, id("fixture"), text("1")),
            segmenter: ProducerRef::new(ProducerType::TestFixture, id("whole"), text("1")),
        };
        let capture = plan
            .build(SourceKind::Text, MediaType::TextPlain, text(body), title)
            .unwrap();
        db.capture_source(&capture).unwrap();
    }
    db
}

fn request(
    namespace: &str,
    time: &str,
    query: &str,
    k: usize,
    allowed: &[Sensitivity],
    mode: SourceSearchMode,
) -> LocalSearchRequest {
    LocalSearchRequest::new(
        id(namespace),
        text(query),
        Timestamp::parse(time).unwrap(),
        k,
        allowed.iter().copied(),
    )
    .unwrap()
    .for_sources_with_mode(SourceSearchScope::default(), mode)
}

fn keys(ids: &[&str]) -> Vec<RecallKey> {
    ids.iter()
        .map(|id| RecallKey {
            object_kind: SOURCE_FRAGMENT_KIND.to_owned(),
            object_id: (*id).to_owned(),
        })
        .collect()
}

// Each entry in passes is one complete set of SQL rows before application ranking or top_k.
fn observe(
    db: &SqliteDatabase,
    request: LocalSearchRequest,
    eligible: &[&str],
    passes: &[&[&str]],
) -> Vec<SourceSearchMatch> {
    let expected: Vec<_> = passes
        .iter()
        .flat_map(|matched| [Step::Eligible(keys(eligible)), Step::Matched(keys(matched))])
        .collect();
    assert!(TRACE.replace(Some(Vec::new())).is_none());
    let result = db.search_source_matches(&request);
    let actual = TRACE.take().unwrap();
    let hits = result.unwrap();
    assert_eq!(actual, expected);
    assert!(eligible_rows(db.connection()).is_empty());
    hits
}

fn ids(hits: &[SourceSearchMatch]) -> Vec<&str> {
    hits.iter()
        .map(|hit| hit.fragment.params().fragment_id.as_str())
        .collect()
}

const PERSONAL: &[&str] = &["below-threshold", "split", "spread", "strong", "tight"];
const BOTH: &[&str] = &[
    "below-threshold",
    "restricted",
    "split",
    "spread",
    "strong",
    "tight",
];

#[test]
fn tightening_access_excludes_exact_hits_before_partial_ranking_and_top_k() {
    let mut db = database();
    for profile in [RecallProfile::HanPhraseV2, RecallProfile::HanPhraseV1] {
        db.change_recall_profile(profile).unwrap();
        let titles = profile == RecallProfile::HanPhraseV2;
        for k in [1, 10] {
            let search =
                |allowed: &[Sensitivity], mode| request("ns", NOW, QUERY, k, allowed, mode);
            let mut passes: Vec<&[&str]> = vec![&["restricted"]];
            if titles && k > 1 {
                passes.push(&[]);
            }
            let allowed = observe(
                &db,
                search(&[Personal, Restricted], PartialIfEmpty),
                BOTH,
                &passes,
            );
            assert_eq!(ids(&allowed), ["restricted"]);
            assert_eq!(allowed[0].match_kind, SourceMatchKind::Body);

            // Only the sensitivity list changes between the two PartialIfEmpty requests.
            let mut empty: Vec<&[&str]> = vec![&[]];
            if titles {
                empty.push(&[]);
            }
            assert!(observe(&db, search(&[Personal], Exact), PERSONAL, &empty).is_empty());
            empty.push(PERSONAL);
            let partial = observe(&db, search(&[Personal], PartialIfEmpty), PERSONAL, &empty);
            assert_eq!(ids(&partial), &["strong", "tight", "spread"][..k.min(3)]);
            assert!(
                partial
                    .iter()
                    .all(|hit| matches!(hit.match_kind, SourceMatchKind::PartialBody { .. }))
            );

            // An empty allowlisted population must bypass MATCH entirely.
            assert!(observe(&db, search(&[Sensitive], PartialIfEmpty), &[], &[]).is_empty());
        }
    }
}

#[test]
fn exact_body_candidates_are_filtered_before_the_single_result_limit() {
    let mut db = database();
    for profile in [RecallProfile::HanPhraseV2, RecallProfile::HanPhraseV1] {
        db.change_recall_profile(profile).unwrap();
        let search =
            |allowed: &[Sensitivity]| request("ns", NOW, "白桦乐团的集合地点", 1, allowed, Exact);
        let allowed = observe(
            &db,
            search(&[Personal, Restricted]),
            BOTH,
            &[&["restricted", "strong"]],
        );
        assert_eq!(allowed.len(), 1);
        assert!(["restricted", "strong"].contains(&ids(&allowed)[0]));
        assert_eq!(allowed[0].match_kind, SourceMatchKind::Body);

        let hits = observe(&db, search(&[Personal]), PERSONAL, &[&["strong"]]);
        assert_eq!(ids(&hits), ["strong"]);
        assert_eq!(hits[0].match_kind, SourceMatchKind::Body);
    }
}

#[test]
fn namespace_and_capture_time_controls_restore_the_corresponding_exact_hit() {
    let mut db = database();
    for profile in [RecallProfile::HanPhraseV2, RecallProfile::HanPhraseV1] {
        db.change_recall_profile(profile).unwrap();
        let foreign = request("other", NOW, QUERY, 1, &[Personal], Exact);
        let hits = observe(&db, foreign, &["foreign"], &[&["foreign"]]);
        assert_eq!(ids(&hits), ["foreign"]);
        assert_eq!(hits[0].match_kind, SourceMatchKind::Body);

        let later = request("ns", "2026-08-03T00:00:00Z", QUERY, 1, &[Personal], Exact);
        let eligible = [
            "below-threshold",
            "future",
            "split",
            "spread",
            "strong",
            "tight",
        ];
        let hits = observe(&db, later, &eligible, &[&["future"]]);
        assert_eq!(ids(&hits), ["future"]);
        assert_eq!(hits[0].match_kind, SourceMatchKind::Body);
    }
}

#[test]
fn title_and_combined_passes_share_the_filtered_population() {
    let mut db = database();
    db.change_recall_profile(RecallProfile::HanPhraseV2)
        .unwrap();
    let search = |allowed: &[Sensitivity]| request("ns", NOW, "合演 白桦", 10, allowed, Exact);
    let allowed = observe(
        &db,
        search(&[Personal, Restricted]),
        BOTH,
        &[
            &[],
            &["below-threshold", "restricted"],
            &["below-threshold", "restricted", "tight"],
        ],
    );
    assert_eq!(allowed.len(), 3);
    assert!(
        allowed
            .iter()
            .any(|h| h.fragment.params().fragment_id.as_str() == "restricted"
                && h.match_kind == SourceMatchKind::Title)
    );
    let hits = observe(
        &db,
        search(&[Personal]),
        PERSONAL,
        &[&[], &["below-threshold"], &["below-threshold", "tight"]],
    );
    assert_eq!(ids(&hits), ["below-threshold", "tight"]);
    assert_eq!(hits[0].match_kind, SourceMatchKind::Title);
    assert_eq!(hits[1].match_kind, SourceMatchKind::TitleAndBody);
}
