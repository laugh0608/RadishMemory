use super::*;

#[test]
fn encrypted_capture_refresh_reads_only_the_committed_lineage() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ready(&mut engine);
    let mut counts = Vec::new();
    let mut run = |command| {
        let before = fixture.provider.key_loads();
        let result = ok(engine.execute(command));
        assert!(result.refresh_error.is_none());
        counts.push(fixture.provider.key_loads() - before);
        result.view.unwrap()
    };
    let imported = run(Command::Import(fixture.input("synthetic file")));
    let file = imported.selected_lineage_id().unwrap();
    let updated = run(Command::Update(fixture.input("updated file")));
    assert_eq!(updated.selected_lineage_id(), Some(file));
    assert_eq!(updated.versions().len(), 2);

    let saved = run(Command::SaveNote(
        NoteFormat::Text,
        None,
        "synthetic note".into(),
    ));
    let note = saved.selected_lineage_id().unwrap();
    assert_ne!(note, file);
    let corrected = run(Command::CorrectNote(
        note.clone(),
        saved.selected_source_id().unwrap().clone(),
        "corrected note".into(),
    ));
    assert_eq!(corrected.selected_lineage_id(), Some(note));
    assert_eq!(corrected.selected_version().unwrap().version().get(), 2);
    assert_eq!(counts, [4, 5, 4, 5]);
}

#[test]
fn encrypted_title_search_round_trip_counts_each_authenticated_action() {
    use RecallProfile::{HanPhraseV1, HanPhraseV2};
    const BODY: &str = "照片文件名写上区域和方向。现场复核当天按这个约定归档。\n";
    let fixture = Fixture::new();
    let mut setup = fixture.engine();
    ready(&mut setup);
    let saved = ok(setup.execute(Command::SaveNote(
        NoteFormat::Text,
        Some(NonEmptyText::new("霁川信标现场拍照约定").unwrap()),
        BODY.into(),
    )));
    let source = saved.view.unwrap().selected_source_id().unwrap().clone();
    ok(setup.execute(Command::ChangeRecallProfile(HanPhraseV1)));
    drop(setup);

    let mut engine = fixture.engine();
    let mut run = |command, expected| {
        let before = fixture.provider.key_loads();
        let result = ok(engine.execute(command));
        assert!(result.refresh_error.is_none());
        assert_eq!(fixture.provider.key_loads() - before, expected);
        result
    };
    let search = || Command::Search("信标 文件名".into());
    assert!(run(Command::StartLibrary, 0).view.is_none());
    assert_eq!(
        run(Command::OpenEncrypted, 2).recall_profile,
        Some(HanPhraseV1)
    );
    assert!(run(search(), 1).view.unwrap().search_results().is_empty());
    let enabled = run(Command::ChangeRecallProfile(HanPhraseV2), 3);
    assert_eq!(enabled.recall_profile, Some(HanPhraseV2));
    assert_eq!(enabled.view.unwrap().selected_source_id(), Some(&source));
    let results = run(search(), 1).view.unwrap();
    let [hit] = results.search_results() else {
        panic!("expected a single combined hit");
    };
    assert_eq!(hit.match_kind(), SourceMatchKind::TitleAndBody);
    assert_eq!(hit.source_id(), &source);
    let selected = run(
        Command::SelectResult(
            hit.lineage_id().clone(),
            source.clone(),
            hit.fragment_id().clone(),
            None,
        ),
        1,
    )
    .view
    .unwrap();
    let excerpt = selected.selected_excerpt().unwrap();
    assert_eq!(excerpt.result.source_id(), &source);
    assert_eq!(excerpt.byte_start as usize, BODY.find("文件名").unwrap());
    assert_eq!(excerpt.text, &BODY[excerpt.byte_start as usize..]);
    let opened = run(
        Command::OpenSearchSource(hit.fragment_id().clone(), excerpt.start),
        1,
    );
    assert_eq!(opened.original_offset, BODY.find("文件名").unwrap());
    let original = opened.original.unwrap();
    assert_eq!(original.params().source_id, source);
    assert_eq!(original.params().content.as_str(), BODY);
    let restored = run(Command::ChangeRecallProfile(HanPhraseV1), 3);
    assert_eq!(restored.recall_profile, Some(HanPhraseV1));
    assert!(restored.view.unwrap().search_results().is_empty());
    assert!(run(search(), 1).view.unwrap().search_results().is_empty());
    assert_eq!(fixture.provider.key_creations(), 1);
}

#[test]
fn preview_line_requires_a_visible_hit_and_revalidates_it_before_delivery() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ready(&mut engine);
    let prefix = "普通行\r\n";
    let text = format!("{prefix}🌉东门集合");
    ok(engine.execute(Command::SaveNote(
        NoteFormat::Text,
        Some(NonEmptyText::new("值班表").unwrap()),
        text.clone(),
    )));
    for (query, start) in [
        ("集合", 0),                          // visible, but not a hit
        ("集合", prefix.len() + 1),           // inside a UTF-8 character
        ("集合", text.find("集合").unwrap()), // inside the line
        ("集合", usize::MAX),
        ("值班表", 0), // title only
    ] {
        ok(engine.execute(Command::Refresh));
        let view = ok(engine.execute(Command::Search(query.into())))
            .view
            .unwrap();
        let hit = &view.search_results()[0];
        let loads = fixture.provider.key_loads();
        let failed = engine.execute(Command::SelectResult(
            hit.lineage_id().clone(),
            hit.source_id().clone(),
            hit.fragment_id().clone(),
            Some(start),
        ));
        assert_eq!(
            failed.error.unwrap().reason(),
            DesktopErrorReason::SelectionInvalid
        );
        assert!(failed.view.is_none() && failed.original.is_none());
        assert_eq!(fixture.provider.key_loads(), loads);
    }
    ok(engine.execute(Command::Refresh));
    let view = ok(engine.execute(Command::Search("集合".into())))
        .view
        .unwrap();
    let hit = &view.search_results()[0];
    let loads = fixture.provider.key_loads();
    fixture
        .provider
        .fail_on_key_load_with(loads + 1, SourceVaultErrorCode::KeyStoreDenied);
    let select = || {
        Command::SelectResult(
            hit.lineage_id().clone(),
            hit.source_id().clone(),
            hit.fragment_id().clone(),
            Some(prefix.len()),
        )
    };
    let denied = engine.execute(select());
    assert_eq!(
        denied
            .error
            .unwrap()
            .application_failure()
            .unwrap()
            .vault_code(),
        Some(SourceVaultErrorCode::KeyStoreDenied)
    );
    assert!(denied.original.is_none() && denied.view.is_none() && denied.recall_profile.is_none());
    let stale = engine.execute(select());
    assert!(stale.error.is_some() && stale.view.is_none());
    assert_eq!(fixture.provider.key_loads(), loads + 1);
}

#[test]
fn edit_hit_cannot_substitute_a_different_line_or_fragment_or_reuse_a_stale_view() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ready(&mut engine);
    let prefix = "🌉集合\r\n";
    for site in ["东门", "西门"] {
        ok(engine.execute(Command::SaveNote(
            NoteFormat::Text,
            None,
            format!("{prefix}{site}集合"),
        )));
    }
    for wrong_fragment in [false, true] {
        ok(engine.execute(Command::Refresh));
        let view = ok(engine.execute(Command::Search("集合".into())))
            .view
            .unwrap();
        let [hit, other] = view.search_results() else {
            panic!("expected two notes")
        };
        ok(engine.execute(Command::SelectResult(
            hit.lineage_id().clone(),
            hit.source_id().clone(),
            hit.fragment_id().clone(),
            Some(prefix.len()),
        )));
        let loads = fixture.provider.key_loads();
        let (fragment, start) = if wrong_fragment {
            (other.fragment_id(), prefix.len())
        } else {
            (hit.fragment_id(), 0) // A valid hit, but not the one selected.
        };
        let rejected = engine.execute(Command::EditSearchLine(fragment.clone(), start));
        assert_eq!(
            rejected.error.unwrap().reason(),
            DesktopErrorReason::SelectionInvalid
        );
        assert!(
            rejected.original.is_none()
                && rejected.edit_position.is_none()
                && rejected.view.is_none()
        );
        let stale = engine.execute(Command::EditSearchLine(
            hit.fragment_id().clone(),
            prefix.len(),
        ));
        assert!(stale.error.is_some() && stale.original.is_none() && stale.edit_position.is_none());
        assert_eq!(fixture.provider.key_loads(), loads);
    }
}

#[test]
fn search_source_rejects_another_fragment_and_invalid_utf8_positions() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ok(engine.execute(Command::OpenPlain));
    for text in ["东门集合", "西门集合"] {
        ok(engine.execute(Command::SaveNote(NoteFormat::Text, None, text.into())));
    }
    for start in [0, 1, "东门集合".len(), usize::MAX] {
        ok(engine.execute(Command::Refresh));
        let results = ok(engine.execute(Command::Search("集合".into())))
            .view
            .unwrap();
        let [first, other] = results.search_results() else {
            panic!("expected two distinct sources");
        };
        ok(engine.execute(Command::SelectResult(
            first.lineage_id().clone(),
            first.source_id().clone(),
            first.fragment_id().clone(),
            None,
        )));
        let hit = if start == 0 { other } else { first };
        let result = engine.execute(Command::OpenSearchSource(hit.fragment_id().clone(), start));
        assert_eq!(
            result.error.unwrap().reason(),
            DesktopErrorReason::SelectionInvalid
        );
        assert!(result.view.is_none() && result.original.is_none());
        assert_eq!(result.original_offset, 0);
    }
}

fn assert_rejected(snapshot: Snapshot, code: SourceVaultErrorCode) {
    assert_eq!(
        snapshot
            .error
            .unwrap()
            .application_failure()
            .unwrap()
            .vault_code(),
        Some(code)
    );
    assert!(snapshot.view.is_none());
    assert!(snapshot.message.is_none());
    assert!(!snapshot.recovery_known);
    assert!(!snapshot.abandonment_available);
    assert!(snapshot.deletion_requests.is_empty());
}

#[test]
fn open_and_explicit_refresh_use_two_loads_and_preserve_selection() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ready(&mut engine);
    for populated in [false, true] {
        if populated {
            ok(engine.execute(Command::Import(fixture.input("First synthetic body"))));
            ok(engine.execute(Command::Import(fixture.input("Second synthetic body"))));
        }
        for command in [Command::OpenEncrypted, Command::Refresh] {
            let loads = fixture.provider.key_loads();
            let result = ok(engine.execute(command));
            assert_eq!(fixture.provider.key_loads() - loads, 2);
            assert!(result.recovery_known);
            assert_eq!(
                result.view.unwrap().sources().len(),
                if populated { 2 } else { 0 }
            );
        }
    }
    let view = ok(engine.execute(Command::Refresh)).view.unwrap();
    let lineage = view.sources().last().unwrap().lineage_id().clone();
    let loads = fixture.provider.key_loads();
    ok(engine.execute(Command::SelectLineage(lineage.clone())));
    assert_eq!(fixture.provider.key_loads() - loads, 1);
    let refreshed = ok(engine.execute(Command::Refresh)).view.unwrap();
    assert_eq!(refreshed.selected_lineage_id(), Some(&lineage));
    assert_eq!(fixture.provider.key_loads() - loads, 3);
    // Ordinary reads/maintenance stay independent; no snapshot key is retained.
    fixture
        .provider
        .fail_key_access(Some(SourceVaultErrorCode::KeyStoreDenied));
    assert!(
        engine
            .execute(Command::Search("synthetic".into()))
            .error
            .is_some()
    );
    assert!(
        engine
            .execute(Command::Export(fixture.export()))
            .error
            .is_some()
    );
    assert!(engine.execute(Command::Verify).error.is_some());
    assert!(!fixture.root.join("export/result.md").exists());
}

#[test]
fn open_and_refresh_fail_closed_at_entry_and_release_without_automatic_retry() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ready(&mut engine);
    ok(engine.execute(Command::Import(fixture.input("Synthetic private view"))));
    for code in [
        SourceVaultErrorCode::KeyStoreCancelled,
        SourceVaultErrorCode::KeyStoreDenied,
        SourceVaultErrorCode::KeyStoreLocked,
        SourceVaultErrorCode::KeyMissing,
        SourceVaultErrorCode::KeyAmbiguous,
        SourceVaultErrorCode::KeyMetadataMismatch,
        SourceVaultErrorCode::KeyStoreFailure,
        SourceVaultErrorCode::KeyCorrupt,
        SourceVaultErrorCode::KeyStoreUnavailable,
    ] {
        for at in [1, 2] {
            for command in [Command::OpenEncrypted, Command::Refresh] {
                ok(engine.execute(Command::OpenEncrypted));
                let loads = fixture.provider.key_loads();
                fixture.provider.fail_on_key_load_with(loads + at, code);
                assert_rejected(engine.execute(command), code);
                assert_eq!(fixture.provider.key_loads(), loads + at);
                assert_eq!(fixture.provider.key_creations(), 1);
            }
        }
    }
    let opened = ok(engine.execute(Command::OpenEncrypted));
    assert_eq!(opened.view.unwrap().sources().len(), 1);
}

#[test]
fn key_replacement_at_release_rejects_even_empty_open_and_refresh() {
    for populated in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        ready(&mut engine);
        if populated {
            ok(engine.execute(Command::Import(fixture.input("Synthetic stored source"))));
        }
        for command in [Command::OpenEncrypted, Command::Refresh] {
            fixture.provider.use_wrong_key(false);
            ok(engine.execute(Command::OpenEncrypted));
            fixture
                .provider
                .replace_on_key_load(fixture.provider.key_loads() + 2);
            assert_rejected(
                engine.execute(command),
                SourceVaultErrorCode::KeyReadbackMismatch,
            );
            assert_eq!(fixture.provider.key_creations(), 1);
        }
    }
}

#[test]
fn failed_explicit_refresh_preserves_original_capture_but_invalidates_recovery() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ready(&mut engine);
    fixture.provider.interrupt_next_capture_after_publish();
    let pending = engine.execute(Command::Import(fixture.input("Original pending snapshot")));
    assert!(pending.holds_capture);
    let inspected = ok(engine.execute(Command::Refresh));
    assert!(inspected.abandonment_available);
    fixture.provider.fail_on_key_load_with(
        fixture.provider.key_loads() + 2,
        SourceVaultErrorCode::KeyStoreCancelled,
    );
    let failed = engine.execute(Command::Refresh);
    assert!(failed.holds_capture);
    assert_rejected(failed, SourceVaultErrorCode::KeyStoreCancelled);
    fs::remove_file(fixture.root.join("input/note.md")).unwrap();
    let retried = ok(engine.execute(Command::RetryOriginal));
    assert!(!retried.holds_original);
    assert_eq!(retried.view.unwrap().sources().len(), 1);
}

#[test]
fn failed_refresh_withdraws_discovered_deletion_without_losing_original_authority() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ready(&mut engine);
    ok(engine.execute(Command::Import(fixture.input("Synthetic deletion target"))));
    fixture.provider.interrupt_next_deletion_after_intent();
    assert!(engine.execute(Command::Delete).holds_original);
    let found = ok(engine.execute(Command::Refresh));
    assert_eq!(found.deletion_requests.len(), 1);
    let original_id = found.deletion_requests[0].clone();
    fixture.provider.fail_on_key_load_with(
        fixture.provider.key_loads() + 2,
        SourceVaultErrorCode::KeyStoreDenied,
    );
    let failed = engine.execute(Command::Refresh);
    assert!(failed.holds_original);
    assert_rejected(failed, SourceVaultErrorCode::KeyStoreDenied);
    assert!(
        engine
            .execute(Command::ResumeDelete(original_id.clone()))
            .error
            .is_some()
    );
    let result = ok(engine.execute(Command::RetryOriginal));
    let evidence = result.last_deletion.unwrap();
    assert_eq!(evidence.params().delete_request_id, original_id);
    assert_eq!(
        evidence.params().overall_status,
        DeletionOverallStatus::Completed
    );
}

#[test]
fn pinned_profile_failure_invalidates_recovery_before_any_key_access() {
    let fixture = crate::startup::tests::Fixture::new();
    let input = Fixture::new();
    let provider = SyntheticLibraryProvider::default();
    let mut engine = Worker::engine(
        crate::startup::Startup::parse(fixture.arguments()).unwrap(),
        || provider.clone(),
    )
    .unwrap();
    ready(&mut engine);
    provider.interrupt_next_capture_after_publish();
    assert!(
        engine
            .execute(Command::Import(
                input.input("Synthetic pending profile check")
            ))
            .holds_capture
    );
    assert!(ok(engine.execute(Command::Refresh)).abandonment_available);
    let path = fixture.root.join("host-profile-v1.txt");
    let bytes = fs::read(&path).unwrap();
    fs::remove_file(&path).unwrap();
    let loads = provider.key_loads();
    let failed = engine.execute(Command::Refresh);
    assert_eq!(
        failed.error.unwrap().reason(),
        DesktopErrorReason::ProfileReadFailed
    );
    assert!(failed.view.is_none());
    assert!(!failed.recovery_known);
    assert!(!failed.abandonment_available);
    assert!(failed.deletion_requests.is_empty());
    assert!(failed.holds_capture);
    assert_eq!(provider.key_loads(), loads);
    fs::write(&path, bytes).unwrap();
    assert!(ok(engine.execute(Command::Refresh)).abandonment_available);
}
