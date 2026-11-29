use super::test_support::{Harness, painted_text};
use super::*;

#[test]
fn only_completed_migration_offers_explicit_encrypted_open() {
    let mut app = Harness::new();
    app.viewport_size = egui::vec2(760.0, 520.0);
    for (startup, expected) in [
        (StartupState::Unavailable, "Recheck library"),
        (
            StartupState::Existing(LibraryFormat::MigrationPending),
            "Migrate / resume bodies…",
        ),
        (
            StartupState::Existing(LibraryFormat::EncryptedObjects),
            "Open encrypted objects",
        ),
    ] {
        app.results
            .send(Snapshot {
                startup,
                ..Snapshot::default()
            })
            .unwrap();
        let output = app.frame(false, vec![]);
        let text = painted_text(&output);
        output.drop_without_applying_deltas();
        assert!(text.contains(expected), "{text}");
        assert_eq!(
            text.contains("Open encrypted objects"),
            startup == StartupState::Existing(LibraryFormat::EncryptedObjects),
        );
        assert!(!text.contains("Retry legacy open"));
        app.no_command();
    }
    app.click("Open encrypted objects")
        .drop_without_applying_deltas();
    assert!(matches!(
        app.commands.try_recv(),
        Ok(Command::OpenEncrypted)
    ));
    app.no_command();
}

#[cfg(target_os = "macos")]
#[test]
fn populated_observation_trace_begins_only_when_the_open_button_is_activated() {
    use super::test_support::{label_position, pointer};
    use crate::worker::tests::{Fixture, key_read_observation, ok};
    use radishmemory_source_vault::{
        LibraryProvider, ObjectDirectory, SourceVaultErrorCode::KeyStoreCancelled,
    };
    use std::{fs, os::unix::fs::PermissionsExt};

    #[derive(Debug)]
    enum Open {
        Success,
        Cancelled,
        DatabaseBusy,
    }
    let library = crate::startup::tests::Fixture::new();
    let output = Fixture::new();
    let provider = &output.provider;
    fs::set_permissions(&output.root, fs::Permissions::from_mode(0o700)).unwrap();
    let saved = ok(key_read_observation::prepare(&library, provider)
        .execute(Command::Import(output.input("synthetic original"))));
    let source = saved.view.unwrap().selected_source_id().unwrap().clone();

    for (case, notice, loads) in [
        (Open::Success, "Encrypted source objects opened.", 2),
        (Open::Cancelled, "KeyStoreCancelled", 1),
        (Open::DatabaseBusy, "SQLite Some(5)", 0),
    ] {
        let trace = fs::canonicalize(&output.root)
            .unwrap()
            .join(format!("{case:?}.jsonl"));
        let mut engine = key_read_observation::observed(&library, provider, &trace);
        let mut app = Harness::new();
        let before = provider.key_loads();
        app.results
            .send(ok(engine.execute(Command::StartLibrary)))
            .unwrap();
        let frame = app.frame(false, vec![]);
        let button = label_position(&frame, "Open encrypted objects");
        frame.drop_without_applying_deltas();

        // Pressing down alone must leave the diagnostic at the startup guide.
        app.frame(false, pointer(button, true))
            .drop_without_applying_deltas();
        app.no_command();
        assert!(!trace.exists());
        assert_eq!(provider.key_loads(), before);

        // Take the competing lock only after the startup guide inspected the format.
        let directory = ObjectDirectory::open_application_directory(&library.root).unwrap();
        let _reader = matches!(case, Open::DatabaseBusy).then(|| {
            let paths = crate::ApplicationPaths::from_data_directory(&library.root).unwrap();
            let profile = crate::profile::load_profile(&paths).unwrap();
            provider
                .open_library_reader(
                    &directory,
                    profile.namespace_id().as_str(),
                    profile.device_id().as_str(),
                )
                .unwrap()
        });
        let before_open = provider.key_loads();
        app.frame(false, pointer(button, false))
            .drop_without_applying_deltas();
        let command = app.commands.try_recv().unwrap();
        assert!(matches!(command, Command::OpenEncrypted));
        if matches!(case, Open::Cancelled) {
            provider.fail_on_key_load_with(before_open + 1, KeyStoreCancelled);
        }
        app.results.send(engine.execute(command)).unwrap();
        let frame = app.frame(false, vec![]);
        let text = painted_text(&frame);
        frame.drop_without_applying_deltas();
        assert!(text.contains(notice), "{case:?}: {text}");
        let outcome = if matches!(case, Open::Success) {
            assert_eq!(
                app.app.controller.as_ref().unwrap().selected_source_id(),
                Some(&source)
            );
            "ok"
        } else {
            assert!(text.contains("Local library unavailable"));
            assert!(app.app.controller.is_none() && !app.app.state.recovery_known);
            assert!(!text.contains(source.as_str()));
            "business_failed"
        };

        let events = fs::read_to_string(&trace).unwrap();
        let action: Vec<_> = events
            .lines()
            .filter(|line| line.contains(r#""operation":"Action""#))
            .collect();
        assert_eq!(action.len(), 2);
        assert!(action[0].contains(r#""edge":"begin""#));
        assert!(action[1].contains(r#""edge":"end""#));
        assert!(action[1].contains(&format!(r#""result":"{outcome}""#)));
        app.frame(false, vec![]).drop_without_applying_deltas();
        app.no_command();
        assert_eq!(provider.key_loads() - before_open, loads);
    }
}
