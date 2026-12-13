//! Real encrypted engine snapshots delivered to production UI; key failures are synthetic.
use super::test_support::{Harness, painted_text};
use super::*;
use crate::worker::tests::{Fixture, ok, ready};
use radishmemory_source_vault::SourceVaultErrorCode;

#[test]
fn single_source_can_show_its_original_before_one_toolbar_refresh() {
    const BODY: &str = "synthetic refresh rehearsal 中文正文";
    let fixture = Fixture::new();
    let mut setup = fixture.engine();
    ready(&mut setup);
    let imported = ok(setup.execute(Command::Import(fixture.input(BODY))));
    let view = imported.view.unwrap();
    let source = view.selected_source_id().unwrap().clone();
    drop(setup);

    let mut engine = fixture.engine();
    let mut h = Harness::new();
    let before_startup = fixture.provider.key_loads();
    h.results
        .send(ok(engine.execute(Command::StartLibrary)))
        .unwrap();
    h.frame(false, vec![]).drop_without_applying_deltas();
    h.no_command();
    assert_eq!(fixture.provider.key_loads(), before_startup);

    h.click("Open encrypted objects")
        .drop_without_applying_deltas();
    let command = h.commands.try_recv().unwrap();
    assert!(matches!(command, Command::OpenEncrypted));
    let opened = ok(engine.execute(command));
    let view = opened.view.as_ref().unwrap();
    assert_eq!(view.sources().len(), 1);
    assert_eq!(view.selected_source_id(), Some(&source));
    assert!(view.search_results().is_empty());
    h.results.send(opened).unwrap();
    h.frame(false, vec![]).drop_without_applying_deltas();
    h.no_command();
    let before_original = fixture.provider.key_loads();
    assert_eq!(before_original - before_startup, 2);

    h.click("View original").drop_without_applying_deltas();
    let command = h.commands.try_recv().unwrap();
    assert!(matches!(command, Command::ReadOriginal { edit: false }));
    h.results.send(ok(engine.execute(command))).unwrap();
    let output = h.frame(false, vec![]);
    assert!(painted_text(&output).contains(BODY));
    output.drop_without_applying_deltas();
    h.no_command();
    let before_refresh = fixture.provider.key_loads();
    assert_eq!(before_refresh - before_original, 1);

    let output = h.click("Refresh");
    assert!(!painted_text(&output).contains(BODY));
    output.drop_without_applying_deltas();
    let command = h.commands.try_recv().unwrap();
    assert!(matches!(command, Command::Refresh));
    let refreshed = ok(engine.execute(command));
    assert_eq!(
        refreshed.view.as_ref().unwrap().selected_source_id(),
        Some(&source)
    );
    h.results.send(refreshed).unwrap();
    let output = h.frame(false, vec![]);
    assert!(!painted_text(&output).contains(BODY));
    output.drop_without_applying_deltas();
    h.no_command();
    assert_eq!(fixture.provider.key_loads() - before_refresh, 2);
    assert_eq!(fixture.provider.key_creations(), 1);
}

#[test]
fn failed_view_original_closes_the_preparation_view_without_retrying() {
    const BODY: &str = "synthetic encrypted preparation original";
    for code in [
        SourceVaultErrorCode::KeyStoreDenied,
        SourceVaultErrorCode::KeyStoreCancelled,
    ] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        ready(&mut engine);
        ok(engine.execute(Command::Import(fixture.input(BODY))));
        let opened = ok(engine.execute(Command::OpenEncrypted));
        let view = opened.view.as_ref().unwrap();
        let title = source_label(view.selected_lineage().unwrap().title()).to_owned();
        let mut h = Harness::new();
        h.results.send(opened).unwrap();
        let output = h.frame(false, vec![]);
        assert!(painted_text(&output).contains(&title));
        output.drop_without_applying_deltas();

        let loads = fixture.provider.key_loads();
        fixture.provider.fail_on_key_load_with(loads + 1, code);
        h.click("View original").drop_without_applying_deltas();
        let command = h.commands.try_recv().unwrap();
        assert!(matches!(command, Command::ReadOriginal { edit: false }));
        h.results.send(engine.execute(command)).unwrap();
        for _ in 0..2 {
            let output = h.frame(false, vec![]);
            let text = painted_text(&output);
            assert!(text.contains("Local library unavailable"));
            assert!(text.contains(&format!("{code:?}")));
            assert!(!text.contains(&title));
            assert!(!text.contains(BODY));
            output.drop_without_applying_deltas();
            assert!(h.app.state.original.is_none());
            h.no_command();
            assert_eq!(fixture.provider.key_loads() - loads, 1);
        }
    }
}

#[test]
fn rejected_authenticated_read_withdraws_the_open_original_until_explicit_recovery() {
    for reopen in [false, true] {
        for (failed_load, code) in [
            (1, SourceVaultErrorCode::KeyStoreDenied),
            (2, SourceVaultErrorCode::KeyStoreDenied),
            (1, SourceVaultErrorCode::KeyStoreCancelled),
            (2, SourceVaultErrorCode::KeyStoreCancelled),
        ] {
            let fixture = Fixture::new();
            let mut engine = fixture.engine();
            ready(&mut engine);
            ok(engine.execute(Command::Import(
                fixture.input("# Synthetic display boundary\nprivateviewtoken 中文资料\n"),
            )));
            let searched = ok(engine.execute(Command::Search("privateviewtoken".into())));
            let view = searched.view.as_ref().unwrap();
            assert_eq!(view.search_results().len(), 1);
            let source = view.selected_source_id().unwrap().clone();
            let title = source_label(view.selected_lineage().unwrap().title()).to_owned();
            let mut h = Harness::new();
            h.results.send(searched).unwrap();
            let output = h.frame(false, vec![]);
            let text = painted_text(&output);
            assert!(text.contains("privateviewtoken"));
            assert!(text.contains(source.as_str()));
            assert!(text.contains(&title));
            output.drop_without_applying_deltas();

            h.click("View original").drop_without_applying_deltas();
            let command = h.commands.try_recv().unwrap();
            assert!(matches!(command, Command::ReadOriginal { edit: false }));
            h.results.send(ok(engine.execute(command))).unwrap();
            let output = h.frame(false, vec![]);
            let text = painted_text(&output);
            assert!(text.contains("Original text") && text.contains("privateviewtoken 中文资料"));
            output.drop_without_applying_deltas();

            let loads = fixture.provider.key_loads();
            fixture
                .provider
                .fail_on_key_load_with(loads + failed_load, code);
            let output = if reopen {
                h.app.send(Command::OpenEncrypted);
                h.frame(false, vec![])
            } else {
                h.click("Refresh")
            };
            let command = h.commands.try_recv().unwrap();
            assert!(matches!(
                (&command, reopen),
                (Command::OpenEncrypted, true) | (Command::Refresh, false)
            ));
            for frame in [output, h.frame(false, vec![])] {
                let text = painted_text(&frame);
                for stale in ["Original text", "privateviewtoken", source.as_str(), &title] {
                    assert!(!text.contains(stale), "stale data while waiting: {stale}");
                }
                assert!(text.contains("Working…"));
                frame.drop_without_applying_deltas();
            }
            assert!(h.app.state.original.is_none());
            assert!(!h.app.can_mutate());
            h.no_command();
            let result = engine.execute(command);
            assert_eq!(
                result
                    .error
                    .as_ref()
                    .unwrap()
                    .application_failure()
                    .unwrap()
                    .vault_code(),
                Some(code)
            );
            h.results.send(result).unwrap();
            for _ in 0..2 {
                let output = h.frame(false, vec![]);
                let text = painted_text(&output);
                assert!(text.contains("Local library unavailable"));
                assert!(text.contains(&format!("{code:?}")));
                for stale in [
                    "Original text",
                    "privateviewtoken",
                    "中文资料",
                    source.as_str(),
                    &title,
                ] {
                    assert!(!text.contains(stale), "stale data still painted: {stale}");
                }
                output.drop_without_applying_deltas();
                assert!(h.app.controller.is_none());
                assert!(!h.app.state.recovery_known);
                assert!(!h.app.can_mutate());
                h.no_command();
                assert_eq!(fixture.provider.key_loads(), loads + failed_load);
            }

            // Recovery must come from a new authenticated command, not the cached view.
            h.click(if reopen {
                "Retry encrypted open"
            } else {
                "Refresh"
            })
            .drop_without_applying_deltas();
            let command = h.commands.try_recv().unwrap();
            assert!(matches!(
                (&command, reopen),
                (Command::OpenEncrypted, true) | (Command::Refresh, false)
            ));
            let recovered = ok(engine.execute(command));
            let view = recovered.view.as_ref().unwrap();
            assert_eq!(view.selected_source_id(), Some(&source));
            assert!(view.search_results().is_empty());
            h.results.send(recovered).unwrap();
            let output = h.frame(false, vec![]);
            let text = painted_text(&output);
            assert!(text.contains(&title));
            assert!(!text.contains("privateviewtoken"));
            output.drop_without_applying_deltas();
            assert!(h.app.state.recovery_known);
            assert!(h.app.can_mutate());
            assert_eq!(fixture.provider.key_loads(), loads + failed_load + 2);
            h.no_command();

            h.app.send(Command::Search("privateviewtoken".into()));
            h.results
                .send(ok(engine.execute(h.commands.try_recv().unwrap())))
                .unwrap();
            let output = h.frame(false, vec![]);
            assert!(painted_text(&output).contains("privateviewtoken"));
            output.drop_without_applying_deltas();
            assert_eq!(fixture.provider.key_creations(), 1);
        }
    }
}

#[test]
fn encrypted_refresh_withdraws_the_original_even_if_dispatch_fails() {
    assert_dispatch_failure_withdraws_original(None);
}

#[test]
fn confirmed_encrypted_search_change_withdraws_the_original_even_if_dispatch_fails() {
    assert_dispatch_failure_withdraws_original(Some("Use text-only search…"));
}

fn assert_dispatch_failure_withdraws_original(confirmation: Option<&str>) {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ready(&mut engine);
    ok(engine.execute(Command::Import(fixture.input("dispatchviewtoken"))));
    let opened = ok(engine.execute(Command::ReadOriginal { edit: false }));
    let source = opened
        .view
        .as_ref()
        .unwrap()
        .selected_source_id()
        .unwrap()
        .clone();
    let mut h = Harness::new();
    h.results.send(opened).unwrap();
    let frame = h.frame(false, vec![]);
    assert!(painted_text(&frame).contains("dispatchviewtoken"));
    frame.drop_without_applying_deltas();

    let loads = fixture.provider.key_loads();
    let button = if let Some(label) = confirmation {
        h.click(label).drop_without_applying_deltas();
        h.click("Cancel").drop_without_applying_deltas();
        assert!(painted_text(&h.frame(false, vec![])).contains("dispatchviewtoken"));
        h.click(label).drop_without_applying_deltas();
        h.no_command();
        "Confirm"
    } else {
        "Refresh"
    };
    // The command receiver is gone before the UI receives a worker result.
    drop(std::mem::replace(
        &mut h.commands,
        std::sync::mpsc::channel().1,
    ));
    for frame in [h.click(button), h.frame(false, vec![])] {
        let text = painted_text(&frame);
        assert!(text.contains("WorkerStopped"));
        for stale in ["Original text", "dispatchviewtoken", source.as_str()] {
            assert!(
                !text.contains(stale),
                "stale data after dispatch failure: {stale}"
            );
        }
        frame.drop_without_applying_deltas();
    }
    assert!(h.app.controller.is_none() && h.app.state.original.is_none());
    assert!(!h.app.can_mutate());
    assert_eq!(fixture.provider.key_loads(), loads);
}

#[test]
fn damaged_object_refresh_withdraws_painted_view_until_repair_and_explicit_refresh() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ready(&mut engine);
    ok(engine.execute(Command::Import(
        fixture.input("# Synthetic integrity boundary\nobjectviewtoken 中文资料\n"),
    )));
    let searched = ok(engine.execute(Command::Search("objectviewtoken".into())));
    let source = searched
        .view
        .as_ref()
        .unwrap()
        .selected_source_id()
        .unwrap()
        .clone();
    let mut h = Harness::new();
    h.results.send(searched).unwrap();
    let output = h.frame(false, vec![]);
    assert!(painted_text(&output).contains("objectviewtoken"));
    output.drop_without_applying_deltas();

    let objects = std::fs::read_dir(fixture.root.join("data/source-objects-v1"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>();
    assert_eq!(objects.len(), 1);
    let original = std::fs::read(&objects[0]).unwrap();
    let mut corrupted = original.clone();
    *corrupted.last_mut().unwrap() ^= 1;
    std::fs::write(&objects[0], &corrupted).unwrap();
    h.click("Refresh").drop_without_applying_deltas();
    let command = h.commands.try_recv().unwrap();
    assert!(matches!(command, Command::Refresh));
    let failed = engine.execute(command);
    assert_eq!(
        failed
            .error
            .as_ref()
            .unwrap()
            .application_failure()
            .unwrap()
            .vault_code(),
        Some(SourceVaultErrorCode::AuthenticationFailed)
    );
    h.results.send(failed).unwrap();
    let output = h.frame(false, vec![]);
    let text = painted_text(&output);
    assert!(text.contains("AuthenticationFailed"));
    assert!(text.contains("Local library unavailable"));
    assert!(!text.contains("objectviewtoken"));
    assert!(!text.contains(source.as_str()));
    assert!(h.app.controller.is_none());
    assert!(!h.app.can_mutate());
    output.drop_without_applying_deltas();
    assert_eq!(std::fs::read(&objects[0]).unwrap(), corrupted);
    h.no_command();

    std::fs::write(&objects[0], &original).unwrap();
    // External repair alone must not cause the old snapshot to reappear.
    h.frame(false, vec![]).drop_without_applying_deltas();
    assert!(h.app.controller.is_none());
    h.no_command();
    h.click("Refresh").drop_without_applying_deltas();
    let recovered = ok(engine.execute(h.commands.try_recv().unwrap()));
    let view = recovered.view.as_ref().unwrap();
    assert_eq!(view.selected_source_id(), Some(&source));
    assert!(view.search_results().is_empty());
    h.results.send(recovered).unwrap();
    h.frame(false, vec![]).drop_without_applying_deltas();
    assert!(h.app.can_mutate());
    h.app.send(Command::Search("objectviewtoken".into()));
    h.results
        .send(ok(engine.execute(h.commands.try_recv().unwrap())))
        .unwrap();
    let output = h.frame(false, vec![]);
    assert!(painted_text(&output).contains("objectviewtoken"));
    output.drop_without_applying_deltas();
    assert_eq!(std::fs::read(&objects[0]).unwrap(), original);
    assert_eq!(fixture.provider.key_creations(), 1);
}
