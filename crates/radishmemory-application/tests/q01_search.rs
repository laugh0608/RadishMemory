//! Fixed synthetic Q01 quality regression for the new default recall profile.
//! Passing this corpus does not replace independent labels or full Q01 acceptance.
#[path = "q01/corpus.rs"]
mod corpus;
#[path = "q01/metrics.rs"]
mod metrics;
#[path = "q01/support.rs"]
mod support;

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

use radishmemory_application::{
    ApplicationError, EncryptedLibraryLocation, LocalLibrary, RecallProfile, SourceSearchMode,
    SourceSearchResult,
};
use radishmemory_core::{Identifier, NonEmptyText, Sensitivity};
use radishmemory_file_entry::{FileCaptureReceipt, FileReadRequest};
use radishmemory_source_vault::acceptance::SyntheticLibraryProvider;
use radishmemory_sqlite as _;
use rusqlite::{Connection, OpenFlags};

use corpus::{CORPUS_VERSION, DOCUMENTS, QUERIES, TOP_K};
use metrics::Metrics;
use support::{Directory, Runtime, config};

type SourceLabels = BTreeMap<Identifier, &'static str>;
type Observation = Vec<Vec<&'static str>>;

fn remember(labels: &mut SourceLabels, label: &'static str, receipt: &FileCaptureReceipt) {
    assert_eq!(receipt.version().get(), 1);
    assert!(labels.insert(receipt.source_id().clone(), label).is_none());
}

fn inputs(directory: &Directory) -> Vec<FileReadRequest> {
    let root = directory.0.join("input");
    fs::create_dir(&root).unwrap();
    DOCUMENTS
        .iter()
        .map(|document| {
            let path = root.join(format!("{}.md", document.label));
            fs::write(&path, document.body).unwrap();
            FileReadRequest::new(&path, vec![root.clone()]).unwrap()
        })
        .collect()
}

fn assert_storage_mode(directory: &Directory, version: u32, inline_bodies: usize, objects: usize) {
    // Read only, after closing the application connection, with no fixture DML.
    let connection = Connection::open_with_flags(
        directory.0.join("library.sqlite3"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    assert_eq!(
        connection
            .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        version
    );
    assert_eq!(
        connection
            .query_row(
                "SELECT count(*) FROM radishmemory_source_bodies",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        i64::try_from(inline_bodies).unwrap()
    );
    if objects > 0 {
        assert_eq!(
            connection
                .query_row(
                    "SELECT count(*) FROM radishmemory_source_vault_references",
                    [],
                    |row| row.get::<_, i64>(0)
                )
                .unwrap(),
            i64::try_from(objects).unwrap()
        );
    }
}

fn observe(
    mode: &str,
    phase: &str,
    labels: &SourceLabels,
    mut search: impl FnMut(
        NonEmptyText,
        usize,
        Vec<Sensitivity>,
    ) -> Result<Vec<SourceSearchResult>, ApplicationError>,
) -> Observation {
    let mut metrics = Metrics::default();
    let mut observations = Vec::new();
    for query in QUERIES {
        // Pass only the unmodified query. Relevance labels never reach search.
        let hits = search(
            NonEmptyText::new(query.text).unwrap(),
            TOP_K,
            vec![Sensitivity::Personal],
        )
        .unwrap();
        assert!(hits.len() <= TOP_K);
        let actual = hits
            .iter()
            .map(|hit| {
                let label = *labels
                    .get(hit.source_id())
                    .expect("unknown source returned");
                let document = DOCUMENTS
                    .iter()
                    .find(|document| document.label == label)
                    .unwrap();
                assert_eq!(hit.version().get(), 1);
                assert_eq!(hit.byte_start(), 0);
                assert_eq!(hit.byte_end(), u64::try_from(document.body.len()).unwrap());
                assert_eq!(hit.content().as_str(), document.body);
                label
            })
            .collect::<Vec<_>>();
        assert_eq!(actual.len(), actual.iter().collect::<BTreeSet<_>>().len());
        let tp = query
            .relevant
            .iter()
            .filter(|label| actual.contains(label))
            .count();
        let extras = actual
            .iter()
            .filter(|label| !query.relevant.contains(label))
            .count();
        metrics.add(query.relevant, &actual);
        println!(
            "Q01 case mode={mode} phase={phase} id={} category={} expected={} actual={} tp={tp} fp={extras}",
            query.label,
            query.category,
            query.relevant.join(","),
            actual.join(",")
        );
        // A separate authorized-sensitivity set must not reveal Personal data.
        assert!(
            search(
                NonEmptyText::new(query.text).unwrap(),
                TOP_K,
                vec![Sensitivity::Restricted]
            )
            .unwrap()
            .is_empty()
        );
        observations.push(actual);
    }
    let quality = if metrics.exact_queries == QUERIES.len() {
        "all_labels_matched"
    } else {
        "gaps_observed"
    };
    println!(
        "Q01 summary corpus={CORPUS_VERSION} mode={mode} phase={phase} top_k={TOP_K} documents={} queries={} tp={} relevant={} retrieved={} fp={} hit_queries={} answered_queries={} exact_queries={} no_answer_false_hits={} no_answer_queries={} quality={quality}",
        DOCUMENTS.len(),
        QUERIES.len(),
        metrics.true_positives,
        metrics.relevant,
        metrics.retrieved,
        metrics.false_positives,
        metrics.hit_queries,
        metrics.answered_queries,
        metrics.exact_queries,
        metrics.no_answer_false_hits,
        metrics.no_answer_queries
    );
    assert_eq!(metrics.true_positives, metrics.relevant);
    assert_eq!(metrics.false_positives, 0);
    assert_eq!(metrics.exact_queries, QUERIES.len());
    observations
}

#[test]
fn q01_new_profile_matches_fixed_labels_across_both_production_entries() {
    let plain_root = Directory::new();
    let requests = inputs(&plain_root);
    let database = plain_root.0.join("library.sqlite3");
    let mut plain = LocalLibrary::open(&database, Runtime::default(), config()).unwrap();
    assert_eq!(plain.recall_profile().unwrap(), RecallProfile::HanPhraseV2);
    plain
        .change_recall_profile(RecallProfile::HanPhraseV1)
        .unwrap();
    let mut plain_labels = SourceLabels::new();
    for (document, request) in DOCUMENTS.iter().zip(&requests) {
        remember(
            &mut plain_labels,
            document.label,
            &plain.import_new_source(request).unwrap(),
        );
    }
    plain.verify_library().unwrap();
    let baseline = observe("v6", "imported", &plain_labels, |q, k, s| {
        plain.search_sources(q, k, s)
    });
    // Positive controls keep the denied-sensitivity checks non-vacuous. These
    // are required lexical behavior, not assertions that known CJK misses stay.
    for (query_id, expected) in [("q03", "d01"), ("q18", "d11"), ("q19", "d11")] {
        let position = QUERIES
            .iter()
            .position(|query| query.label == query_id)
            .unwrap();
        assert_eq!(baseline[position], vec![expected]);
    }
    let (runtime, config) = plain.close();
    assert_storage_mode(&plain_root, 6, DOCUMENTS.len(), 0);
    let mut plain = LocalLibrary::open(&database, runtime, config.clone()).unwrap();
    assert_eq!(plain.recall_profile().unwrap(), RecallProfile::HanPhraseV1);
    assert_eq!(
        baseline,
        observe("v6", "reopened", &plain_labels, |q, k, s| plain
            .search_sources(q, k, s))
    );
    plain.rebuild_recall().unwrap();
    plain.verify_library().unwrap();
    assert_eq!(plain.recall_profile().unwrap(), RecallProfile::HanPhraseV1);
    assert_eq!(
        baseline,
        observe("v6", "rebuilt", &plain_labels, |q, k, s| plain
            .search_sources(q, k, s))
    );
    plain
        .change_recall_profile(RecallProfile::HanPhraseV2)
        .unwrap();
    let exact = observe("v6", "titles-enabled", &plain_labels, |q, k, s| {
        plain.search_sources(q, k, s)
    });
    let browse = SourceSearchMode::PartialIfEmpty;
    assert_eq!(
        exact,
        observe("v6", "browse", &plain_labels, |q, k, s| {
            plain.search_sources_with_mode(q, k, s, Default::default(), browse)
        })
    );
    drop(plain.close());

    let encrypted_root = Directory::new();
    let requests = inputs(&encrypted_root);
    let mut empty = LocalLibrary::open(
        encrypted_root.0.join("library.sqlite3"),
        Runtime::default(),
        config.clone(),
    )
    .unwrap();
    empty
        .change_recall_profile(RecallProfile::HanPhraseV1)
        .unwrap();
    let (runtime, config) = empty.close();
    let provider = SyntheticLibraryProvider::default();
    let location =
        EncryptedLibraryLocation::with_provider(&encrypted_root.0, config, provider.clone())
            .unwrap();
    location.initialize_key().unwrap();
    assert_eq!(location.migrate_bodies().unwrap().objects_verified, 0);
    assert_eq!(
        location.verify_library().unwrap().recall_profile,
        RecallProfile::HanPhraseV1
    );
    let mut encrypted = location.open(runtime).unwrap();
    let mut encrypted_labels = SourceLabels::new();
    for (document, request) in DOCUMENTS.iter().zip(&requests) {
        let capture = encrypted.prepare_import_new_source(request).unwrap();
        remember(
            &mut encrypted_labels,
            document.label,
            &encrypted.capture_source(&capture).unwrap(),
        );
    }
    assert_eq!(
        baseline,
        observe("encrypted", "imported", &encrypted_labels, |q, k, s| {
            encrypted.search_sources(q, k, s)
        })
    );
    let (runtime, location) = encrypted.close();
    assert_storage_mode(&encrypted_root, 9, 0, DOCUMENTS.len());
    let mut encrypted = location.open(runtime).unwrap();
    assert_eq!(
        baseline,
        observe("encrypted", "reopened", &encrypted_labels, |q, k, s| {
            encrypted.search_sources(q, k, s)
        })
    );
    let (runtime, location) = encrypted.close();
    location.rebuild_recall().unwrap();
    assert_eq!(
        location.verify_library().unwrap().recall_profile,
        RecallProfile::HanPhraseV1
    );
    let mut encrypted = location.open(runtime).unwrap();
    assert_eq!(
        baseline,
        observe("encrypted", "rebuilt", &encrypted_labels, |q, k, s| {
            encrypted.search_sources(q, k, s)
        })
    );
    let (runtime, location) = encrypted.close();
    location
        .change_recall_profile(RecallProfile::HanPhraseV2)
        .unwrap();
    let mut encrypted = location.open(runtime).unwrap();
    let exact = observe(
        "encrypted",
        "titles-enabled",
        &encrypted_labels,
        |q, k, s| encrypted.search_sources(q, k, s),
    );
    assert_eq!(
        exact,
        observe("encrypted", "browse", &encrypted_labels, |q, k, s| {
            encrypted.search_sources_with_mode(q, k, s, Default::default(), browse)
        })
    );
    assert_eq!(provider.key_creations(), 1);
    drop(encrypted.close());
}

#[test]
fn separated_weekdays_filter_partial_sources_before_top_k() {
    use radishmemory_application::{NoteFormat, SourceMatchKind};
    let root = Directory::new();
    let mut library =
        LocalLibrary::open(root.0.join("library.sqlite3"), Runtime::default(), config()).unwrap();
    let assignments = [
        ("紫藤组", "蓝染围裙"),
        ("百合组", "工作证"),
        ("山茶组", "蓝染围裙"),
        ("水杉组", "蓝染围裙"),
        ("松针组", "蓝染围裙"),
        ("月季组", "工具箱"),
        ("茉莉组", "蓝染围裙"),
    ];
    for (group, item) in assignments {
        library
            .save_note(
                NoteFormat::Text,
                None,
                format!("周日，{group}的{item}领取地点为东门。"),
            )
            .unwrap();
    }
    // The conflicting title would outscore the valid body in V2.
    let title = library
        .save_note(
            NoteFormat::Text,
            Some(NonEmptyText::new("周日，玻璃工坊入场证发放处").unwrap()),
            "另见附件。".into(),
        )
        .unwrap();
    let body = library
        .save_note(NoteFormat::Text, None, "周六，玻璃工坊入场证。".into())
        .unwrap();
    for profile in [RecallProfile::HanPhraseV2, RecallProfile::HanPhraseV1] {
        library.change_recall_profile(profile).unwrap();
        let mut search = |query: &str| {
            library
                .search_sources_with_mode(
                    NonEmptyText::new(query).unwrap(),
                    1,
                    [Sensitivity::Personal],
                    Default::default(),
                    SourceSearchMode::PartialIfEmpty,
                )
                .unwrap()
        };
        for (group, item) in assignments {
            let hits = search(&format!("周日 {group} {item}"));
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].match_kind(), SourceMatchKind::Body);
            assert!(hits[0].content().as_str().contains(group));
            assert!(search(&format!("周六 {group} {item}")).is_empty());
        }
        let hits = search("周六 玻璃工坊 入场证 发放处");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].source_id(), body.source_id());
        assert!(matches!(
            hits[0].match_kind(),
            SourceMatchKind::PartialBody { .. }
        ));
        if profile == RecallProfile::HanPhraseV2 {
            let hits = search("周日 玻璃工坊 入场证 发放位置");
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].source_id(), title.source_id());
            assert_eq!(hits[0].match_kind(), SourceMatchKind::PartialTitle);
        }
    }
}

#[test]
fn q01_fixture_labels_are_unique_resolvable_and_fit_fixed_top_k() {
    let labels = DOCUMENTS
        .iter()
        .map(|document| document.label)
        .collect::<BTreeSet<_>>();
    assert_eq!(labels.len(), DOCUMENTS.len());
    let queries = QUERIES
        .iter()
        .map(|query| query.label)
        .collect::<BTreeSet<_>>();
    assert_eq!(queries.len(), QUERIES.len());
    for query in QUERIES {
        assert!(query.relevant.len() <= TOP_K);
        assert_eq!(
            query.relevant.len(),
            query.relevant.iter().collect::<BTreeSet<_>>().len()
        );
        assert!(query.relevant.iter().all(|label| labels.contains(label)));
        assert!(!query.text.trim().is_empty());
    }
}
