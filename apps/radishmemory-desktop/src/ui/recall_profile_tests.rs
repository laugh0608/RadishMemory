//! Real worker transitions behind headless confirmation, including late failure.
use super::{test_support::Harness, *};
use crate::worker::tests::{Fixture, ok, ready};
use radishmemory_application::RecallProfile;
use radishmemory_source_vault::SourceVaultErrorCode;

fn visible_label(output: &egui::FullOutput, label: &str) {
    let viewport = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(760.0, 520.0));
    let shape = output
        .shapes
        .iter()
        .find(|shape| {
            matches!(
                &shape.shape,
                egui::epaint::Shape::Text(text) if text.galley.text() == label
            )
        })
        .unwrap_or_else(|| panic!("missing minimum-viewport label: {label}"));
    let egui::epaint::Shape::Text(text) = &shape.shape else {
        unreachable!()
    };
    let bounds = egui::Rect::from_min_size(text.pos, text.galley.size());
    assert!(
        viewport.expand(1.0).contains_rect(bounds),
        "label outside viewport: {label}: {bounds:?}"
    );
    assert!(
        shape.clip_rect.expand(1.0).contains_rect(bounds),
        "label clipped: {label}: {bounds:?}"
    );
}

#[test]
fn deletion_receipt_upgrade_requires_confirmation_at_minimum_viewport() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    let mut snapshot = ok(engine.execute(Command::OpenPlain));
    // The worker and application tests cover storage readiness. Exercise the
    // old-library snapshot here without changing the test database format.
    snapshot.deletion_evidence_upgrade_required = true;
    let mut h = Harness::new();
    h.viewport_size = egui::vec2(760.0, 520.0);
    h.results.send(snapshot).unwrap();
    h.frame(false, vec![]).drop_without_applying_deltas();
    let button = "Upgrade deletion receipts…";
    h.click(button).drop_without_applying_deltas();
    h.frame(false, vec![]).drop_without_applying_deltas();
    let modal = h.frame(false, vec![]);
    visible_label(&modal, "Cancel");
    visible_label(&modal, "Confirm");
    modal.drop_without_applying_deltas();
    h.click("Cancel").drop_without_applying_deltas();
    h.no_command();
    h.click(button).drop_without_applying_deltas();
    h.click("Confirm").drop_without_applying_deltas();
    assert!(matches!(
        h.commands.try_recv().unwrap(),
        Command::UpgradeDeletionEvidence
    ));
    h.no_command();
}

#[test]
fn old_recall_upgrade_and_downgrade_controls_are_reachable_at_minimum_viewport() {
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        ok(engine.execute(Command::Import(
            fixture.named_input("项目资料-v1.md", "项目默认使用红色主题。recallnativea1\n"),
        )));
        ok(engine.execute(Command::Update(fixture.named_input(
            "项目资料-v2.md",
            "\u{feff}项目默认使用蓝色主题。API 接口；recallnativea2\r\n",
        ))));
        ok(engine.execute(Command::Import(fixture.named_input(
            "评审事项.md",
            "评审会议安排在周三上午，主题是资料治理。recallnativeb1\r\n",
        ))));
        ok(engine.execute(Command::ChangeRecallProfile(RecallProfile::LegacyUnicode61)));
        let populated = ok(engine.execute(Command::Search("recallnativea2".into())));
        assert_eq!(populated.view.as_ref().unwrap().sources().len(), 2);
        assert_eq!(populated.view.as_ref().unwrap().search_results().len(), 1);
        let mut h = Harness::new();
        h.viewport_size = egui::vec2(760.0, 520.0);
        h.results.send(populated).unwrap();
        h.frame(false, vec![]).drop_without_applying_deltas();
        let output = h.frame(false, vec![]);
        for label in [
            "Enable Chinese phrase search…",
            "Search",
            "Export selected version…",
            "Update from file…",
        ] {
            visible_label(&output, label);
        }
        output.drop_without_applying_deltas();
        h.no_command();
        for (button, target, explanation) in [
            (
                "Enable Chinese phrase search…",
                RecallProfile::HanPhraseV1,
                "Enable contiguous Chinese phrase matching and rebuild the search index. Earlier clients require legacy search and compatible library formats. Source bodies and their encryption mode are unchanged. Encrypted mode reads the existing system key.",
            ),
            (
                "Use legacy search…",
                RecallProfile::LegacyUnicode61,
                "Rebuild the legacy search index. Chinese short words may be missed again. This does not restore an old backup or change source bodies, encryption mode, or deletion receipt format. Encrypted mode reads the existing system key.",
            ),
        ] {
            let loads = fixture.provider.key_loads();
            h.click(button).drop_without_applying_deltas();
            assert!(
                h.app.confirmation.is_some(),
                "confirmation did not open: {button}"
            );
            // Match click(): allow the newly created egui window to settle.
            h.frame(false, vec![]).drop_without_applying_deltas();
            let modal = h.frame(false, vec![]);
            visible_label(&modal, explanation);
            visible_label(&modal, "Cancel");
            visible_label(&modal, "Confirm");
            modal.drop_without_applying_deltas();
            h.click("Cancel").drop_without_applying_deltas();
            h.no_command();
            assert_eq!(fixture.provider.key_loads(), loads);
            h.click(button).drop_without_applying_deltas();
            h.click("Confirm").drop_without_applying_deltas();
            let command = h.commands.try_recv().unwrap();
            assert!(matches!(command, Command::ChangeRecallProfile(profile) if profile == target));
            h.no_command();
            let changed = ok(engine.execute(command));
            assert_eq!(changed.recall_profile, Some(target));
            assert!(changed.view.as_ref().unwrap().search_results().is_empty());
            h.results.send(changed).unwrap();
            h.frame(false, vec![]).drop_without_applying_deltas();
        }
    }
}

#[test]
fn recall_format_confirmation_cancel_and_confirm_dispatch_exactly_once() {
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        ok(engine.execute(Command::ChangeRecallProfile(RecallProfile::HanPhraseV1)));
        ok(engine.execute(Command::Import(fixture.input("项目默认使用蓝色主题。"))));
        let populated = ok(engine.execute(Command::Search("蓝色".into())));
        assert_eq!(populated.view.as_ref().unwrap().search_results().len(), 1);
        let mut h = Harness::new();
        h.results.send(populated).unwrap();
        h.frame(false, vec![]).drop_without_applying_deltas();
        let loads = fixture.provider.key_loads();
        h.click("Use legacy search…").drop_without_applying_deltas();
        h.no_command();
        h.click("Cancel").drop_without_applying_deltas();
        h.no_command();
        assert_eq!(fixture.provider.key_loads(), loads);
        h.click("Use legacy search…").drop_without_applying_deltas();
        h.click("Confirm").drop_without_applying_deltas();
        let command = h.commands.try_recv().unwrap();
        assert!(matches!(
            command,
            Command::ChangeRecallProfile(RecallProfile::LegacyUnicode61)
        ));
        h.no_command();
        assert!(h.app.busy());
        let changed = ok(engine.execute(command));
        assert_eq!(changed.recall_profile, Some(RecallProfile::LegacyUnicode61));
        assert!(changed.view.as_ref().unwrap().search_results().is_empty());
        h.results.send(changed).unwrap();
        h.frame(false, vec![]).drop_without_applying_deltas();
        h.click("Enable Chinese phrase search…")
            .drop_without_applying_deltas();
        h.click("Confirm").drop_without_applying_deltas();
        let command = h.commands.try_recv().unwrap();
        assert!(matches!(
            command,
            Command::ChangeRecallProfile(RecallProfile::HanPhraseV1)
        ));
        let restored = ok(engine.execute(command));
        assert_eq!(restored.recall_profile, Some(RecallProfile::HanPhraseV1));
        assert_eq!(
            ok(engine.execute(Command::Search("蓝色".into())))
                .view
                .unwrap()
                .search_results()
                .len(),
            1
        );
    }
}

#[test]
fn explicit_title_search_returns_the_current_original_in_both_body_modes() {
    use super::test_support::painted_text;

    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        ok(engine.execute(Command::ChangeRecallProfile(RecallProfile::HanPhraseV1)));
        let title_note = ok(engine.execute(Command::SaveNote(
            NoteFormat::Text,
            Some(NonEmptyText::new("霁川信标复核").unwrap()),
            "霁川信标旧正文".into(),
        )));
        let view = title_note.view.unwrap();
        let lineage = view.selected_lineage_id().unwrap().clone();
        let original = view.selected_source_id().unwrap().clone();
        ok(engine.execute(Command::CorrectNote(lineage, original, "现行正文".into())));
        ok(engine.execute(Command::SaveNote(
            NoteFormat::Text,
            Some(NonEmptyText::new("霁川信标清单").unwrap()),
            "霁川信标正文 命中".into(),
        )));
        let mut harness = Harness::new();
        let baseline = ok(engine.execute(Command::Search("霁川信标".into())));
        assert_eq!(baseline.view.as_ref().unwrap().search_results().len(), 1);
        harness.results.send(baseline).unwrap();
        harness
            .click("Enable title search…")
            .drop_without_applying_deltas();
        harness.click("Cancel").drop_without_applying_deltas();
        harness.no_command();
        harness
            .click("Enable title search…")
            .drop_without_applying_deltas();
        harness.click("Confirm").drop_without_applying_deltas();
        let command = harness.commands.try_recv().unwrap();
        assert!(matches!(
            command,
            Command::ChangeRecallProfile(RecallProfile::HanPhraseV2)
        ));
        harness.no_command();
        let upgraded = ok(engine.execute(command));
        assert_eq!(upgraded.recall_profile, Some(RecallProfile::HanPhraseV2));
        assert!(upgraded.view.as_ref().unwrap().search_results().is_empty());
        harness.results.send(upgraded).unwrap();
        harness.app.search_query = "霁川信标".into();
        harness.click("Search").drop_without_applying_deltas();
        let searched = ok(engine.execute(harness.commands.try_recv().unwrap()));
        let [body, title] = searched.view.as_ref().unwrap().search_results() else {
            panic!("expected one body match and one separate title match");
        };
        assert!(!body.title_only());
        assert!(title.title_only());
        assert_eq!(title.version().get(), 2);
        assert_eq!(title.content().as_str(), "现行正文");
        let link = format!(
            "霁川信标复核 · v2 · bytes {}..{}",
            title.byte_start(),
            title.byte_end()
        );
        harness.results.send(searched).unwrap();
        let output = harness.frame(false, vec![]);
        assert!(painted_text(&output).contains("Title match"));
        output.drop_without_applying_deltas();
        harness.click(&link).drop_without_applying_deltas();
        assert!(harness.app.pending_result_focus.is_none());
        let selected = ok(engine.execute(harness.commands.try_recv().unwrap()));
        let view = selected.view.as_ref().unwrap();
        assert!(!view.search_results()[0].title_only());
        assert!(view.search_results()[1].title_only());
        let excerpt = view.selected_excerpt().unwrap();
        assert_eq!(excerpt.text, "现行正文");
        assert_eq!(excerpt.byte_start, 0);
        let lineage = view.selected_lineage_id().unwrap().clone();
        let v2 = view.selected_source_id().unwrap().clone();
        harness.results.send(selected).unwrap();
        let output = harness.frame(false, vec![]);
        assert!(painted_text(&output).contains("Title match"));
        output.drop_without_applying_deltas();
        harness
            .click("View original")
            .drop_without_applying_deltas();
        let original = ok(engine.execute(harness.commands.try_recv().unwrap()));
        assert_eq!(
            original
                .original
                .as_ref()
                .unwrap()
                .params()
                .content
                .as_str(),
            "现行正文"
        );

        let mut other = fixture.engine();
        ok(other.execute(if encrypted {
            Command::OpenEncrypted
        } else {
            Command::OpenPlain
        }));
        let corrected = ok(other.execute(Command::CorrectNote(lineage, v2, "修订正文".into())));
        let corrected_view = corrected.view.unwrap();
        let v3 = corrected_view.selected_source_id().unwrap();
        harness.results.send(original).unwrap();
        harness.click(&link).drop_without_applying_deltas();
        let refreshed = ok(engine.execute(harness.commands.try_recv().unwrap()));
        assert!(
            refreshed
                .message
                .as_deref()
                .unwrap()
                .contains("Source changed")
        );
        assert!(refreshed.original.is_none());
        let view = refreshed.view.as_ref().unwrap();
        assert!(view.selected_excerpt().is_none());
        assert_eq!(view.selected_source_id(), Some(v3));
        let [body, title] = view.search_results() else {
            panic!("expected the body match and refreshed title match");
        };
        assert!(!body.title_only());
        assert!(title.title_only());
        assert_eq!(title.source_id(), v3);
        assert_eq!(title.version().get(), 3);
        assert_eq!(title.content().as_str(), "修订正文");
        harness.results.send(refreshed).unwrap();
        let output = harness.frame(false, vec![]);
        let visible = painted_text(&output);
        assert!(visible.contains("Title match"));
        assert!(!visible.contains("现行正文"));
        assert!(!visible.contains("Original text"));
        output.drop_without_applying_deltas();

        ok(engine.execute(Command::Delete));
        let remaining = ok(engine.execute(Command::Search("霁川信标".into())));
        assert_eq!(remaining.view.as_ref().unwrap().search_results().len(), 1);
        harness.results.send(remaining).unwrap();
        harness
            .click("Use text-only search…")
            .drop_without_applying_deltas();
        harness.click("Confirm").drop_without_applying_deltas();
        let command = harness.commands.try_recv().unwrap();
        assert!(matches!(
            command,
            Command::ChangeRecallProfile(RecallProfile::HanPhraseV1)
        ));
        harness.no_command();
        assert_eq!(
            ok(engine.execute(command)).recall_profile,
            Some(RecallProfile::HanPhraseV1)
        );
    }
}

#[test]
fn recall_change_failure_withdraws_views_and_refresh_reports_actual_commit_state() {
    for after_commit in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        ready(&mut engine);
        ok(engine.execute(Command::Import(fixture.input("项目默认使用蓝色主题。"))));
        ok(engine.execute(Command::Search("蓝色".into())));
        let loads = fixture.provider.key_loads();
        fixture.provider.fail_on_key_load_with(
            loads + if after_commit { 2 } else { 1 },
            SourceVaultErrorCode::KeyStoreLocked,
        );
        let failed = engine.execute(Command::ChangeRecallProfile(RecallProfile::LegacyUnicode61));
        if after_commit {
            assert!(failed.error.is_none());
            assert!(failed.refresh_error.is_some());
        } else {
            assert!(failed.error.is_some());
        }
        assert!(failed.view.is_none());
        assert!(failed.recall_profile.is_none());
        let recovered = ok(engine.execute(Command::Refresh));
        assert_eq!(
            recovered.recall_profile,
            Some(if after_commit {
                RecallProfile::LegacyUnicode61
            } else {
                RecallProfile::HanPhraseV2
            })
        );
        assert!(recovered.view.unwrap().search_results().is_empty());
        assert_eq!(fixture.provider.key_creations(), 1);
    }
}

#[test]
fn encrypted_title_switch_withdraws_the_view_while_waiting_and_recovers_the_committed_format() {
    use super::test_support::painted_text;
    use RecallProfile::{HanPhraseV1, HanPhraseV2};
    use SourceVaultErrorCode::{KeyStoreCancelled, KeyStoreDenied};

    for (initial, target, button, code) in [
        (
            HanPhraseV1,
            HanPhraseV2,
            "Enable title search…",
            KeyStoreDenied,
        ),
        (
            HanPhraseV2,
            HanPhraseV1,
            "Use text-only search…",
            KeyStoreCancelled,
        ),
    ] {
        // Maintenance, then the post-commit catalog and selected versions.
        for at in 1..=3 {
            let fixture = Fixture::new();
            let mut engine = fixture.engine();
            ready(&mut engine);
            if initial == HanPhraseV1 {
                ok(engine.execute(Command::ChangeRecallProfile(initial)));
            }
            let title = "霁川信标现场拍照约定";
            let body = "照片文件名写上区域和方向。";
            ok(engine.execute(Command::SaveNote(
                NoteFormat::Text,
                Some(NonEmptyText::new(title).unwrap()),
                body.into(),
            )));
            let query = if initial == HanPhraseV1 {
                "文件名"
            } else {
                "信标 文件名"
            };
            ok(engine.execute(Command::Search(query.into())));
            let opened = ok(engine.execute(Command::ReadOriginal { edit: false }));
            let view = opened.view.as_ref().unwrap();
            assert_eq!(view.search_results().len(), 1);
            let source = view.selected_source_id().unwrap().clone();
            let mut h = Harness::new();
            h.results.send(opened).unwrap();
            let before = painted_text(&h.frame(false, vec![]));
            let private = ["Original text", title, body, source.as_str()];
            assert!(private.iter().all(|s| before.contains(s)));
            let loads = fixture.provider.key_loads();
            fixture.provider.fail_on_key_load_with(loads + at, code);
            h.click(button).drop_without_applying_deltas();
            h.no_command();
            for frame in [h.click("Confirm"), h.frame(false, vec![])] {
                let text = painted_text(&frame);
                assert!(
                    private.iter().all(|s| !text.contains(s)),
                    "stale data on load {at}"
                );
                assert!(text.contains("may ask for key access more than once"));
                assert!(h.app.busy() && !h.app.can_mutate());
                frame.drop_without_applying_deltas();
            }
            let command = h.commands.try_recv().unwrap();
            assert!(matches!(command, Command::ChangeRecallProfile(t) if t == target));
            h.no_command();
            let failed = engine.execute(command);
            assert_eq!(failed.error.is_some(), at == 1);
            assert_eq!(failed.refresh_error.is_some(), at > 1);
            assert!(failed.view.is_none() && failed.recall_profile.is_none());
            h.results.send(failed).unwrap();
            for _ in 0..2 {
                let text = painted_text(&h.frame(false, vec![]));
                assert!(text.contains("Local library unavailable"));
                assert!(text.contains(&format!("{code:?}")));
                assert_eq!(text.contains("do not repeat the write"), at > 1);
                assert!(private.iter().all(|s| !text.contains(s)));
                assert!(!h.app.busy() && h.app.controller.is_none());
                h.no_command();
                assert_eq!(fixture.provider.key_loads(), loads + at);
            }
            h.click("Refresh").drop_without_applying_deltas();
            let refresh = h.commands.try_recv().unwrap();
            assert!(matches!(refresh, Command::Refresh));
            let recovered = ok(engine.execute(refresh));
            assert_eq!(
                recovered.recall_profile,
                Some(if at == 1 { initial } else { target })
            );
            assert!(recovered.view.as_ref().unwrap().search_results().is_empty());
            h.results.send(recovered).unwrap();
            let text = painted_text(&h.frame(false, vec![]));
            assert!(text.contains(title) && !text.contains(body));
            assert_eq!(fixture.provider.key_loads(), loads + at + 2);
            assert_eq!(fixture.provider.key_creations(), 1);
            h.no_command();
        }
    }
}

#[test]
fn pending_original_request_blocks_recall_change_before_provider_access() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ready(&mut engine);
    fixture.provider.interrupt_next_capture_after_publish();
    let pending = engine.execute(Command::Import(fixture.input("合成蓝色主题。")));
    assert!(pending.error.is_some());
    assert!(pending.holds_original);
    let loads = fixture.provider.key_loads();
    assert!(
        engine
            .execute(Command::ChangeRecallProfile(RecallProfile::LegacyUnicode61))
            .error
            .is_some()
    );
    assert_eq!(fixture.provider.key_loads(), loads);
    ok(engine.execute(Command::RetryOriginal));
    assert_eq!(
        ok(engine.execute(Command::ChangeRecallProfile(RecallProfile::LegacyUnicode61)))
            .recall_profile,
        Some(RecallProfile::LegacyUnicode61)
    );
}

fn press(key: egui::Key) -> Vec<egui::Event> {
    [true, false]
        .map(|pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        })
        .into()
}

fn enter(harness: &mut Harness) -> Command {
    harness.no_command();
    harness
        .frame(false, press(egui::Key::Enter))
        .drop_without_applying_deltas();
    let command = harness.commands.try_recv().unwrap();
    harness.no_command();
    // Include a real busy frame, with the old results withdrawn before delivery.
    let busy = harness.frame(false, vec![]);
    assert!(harness.app.busy());
    assert!(!test_support::painted_text(&busy).contains("Title match"));
    command
}

fn assert_focus(harness: &mut Harness, role: egui::accesskit::Role, label: &str) {
    // Focus must survive the delivery frame and the next idle frame.
    for _ in 0..2 {
        let frame = harness.frame(false, vec![]);
        let tree = frame.platform_output.accesskit_update.as_ref().unwrap();
        let (_, node) = tree.nodes.iter().find(|(id, _)| *id == tree.focus).unwrap();
        assert_eq!(node.role(), role, "expected focus on {label}");
        assert_eq!(node.label(), Some(label));
        assert!(node.supports_action(egui::accesskit::Action::Click));
        harness.no_command();
    }
}

fn activate_result_from_keyboard(harness: &mut Harness, label: &str) -> Command {
    use egui::accesskit::{Action, Role};
    // Traverse the actual focus order. Never assign focus or dispatch a synthetic click.
    harness.frame(false, vec![]).drop_without_applying_deltas();
    for _ in 0..64 {
        let frame = harness.frame(false, press(egui::Key::Tab));
        let tree = frame.platform_output.accesskit_update.as_ref().unwrap();
        let focused = tree.nodes.iter().find(|(id, _)| *id == tree.focus);
        if let Some((_, node)) = focused
            && node.label() == Some(label)
        {
            assert_eq!(node.role(), Role::Link);
            assert!(node.supports_action(Action::Click));
            let command = enter(harness);
            assert!(matches!(command, Command::SelectResult(..)));
            return command;
        }
    }
    panic!("Tab never reached the result link {label}");
}

#[test]
fn keyboard_opens_a_specific_hit_line_and_refreshes_a_stale_line_without_jumping() {
    use egui::accesskit::Role;
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ok(engine.execute(Command::OpenPlain));
    let prefix = "集合通知\r\n🌉沿河步行。\r\n";
    let last = "晚班集合在东门。";
    let saved = ok(engine.execute(Command::SaveNote(
        NoteFormat::Text,
        Some(NonEmptyText::new("值班笔记").unwrap()),
        format!("{prefix}{last}\n带工牌。"),
    )));
    let view = saved.view.unwrap();
    let lineage = view.selected_lineage_id().unwrap().clone();
    let source = view.selected_source_id().unwrap().clone();
    let mut h = Harness::new();
    h.context.enable_accesskit();
    h.results
        .send(ok(engine.execute(Command::Search("集合".into()))))
        .unwrap();
    h.click("🌉沿河步行。").drop_without_applying_deltas();
    h.no_command();
    let selected = ok(engine.execute(activate_result_from_keyboard(&mut h, last)));
    let hit = selected.view.as_ref().unwrap().selected_excerpt().unwrap();
    assert_eq!(hit.start, prefix.len());
    assert_eq!(hit.text, "晚班集合在东门。\n带工牌。");
    h.results.send(selected).unwrap();
    assert_focus(&mut h, Role::Button, "View original");
    let original = ok(engine.execute(enter(&mut h)));
    assert_eq!(original.original_offset, prefix.len());
    h.results.send(original).unwrap();

    let mut writer = fixture.engine();
    ok(writer.execute(Command::OpenPlain));
    let updated = "新集合点在西门。";
    ok(writer.execute(Command::CorrectNote(lineage, source, updated.into())));
    let refreshed = ok(engine.execute(activate_result_from_keyboard(&mut h, last)));
    assert!(refreshed.original.is_none());
    assert!(
        refreshed
            .view
            .as_ref()
            .unwrap()
            .selected_excerpt()
            .is_none()
    );
    h.results.send(refreshed).unwrap();
    let title = format!("值班笔记 · v2 · bytes 0..{}", updated.len());
    assert_focus(&mut h, Role::Link, &title);
    let text = test_support::painted_text(&h.frame(false, vec![]));
    assert!(text.contains(updated) && !text.contains(last));
}

#[test]
fn keyboard_opens_only_current_title_hits_before_and_after_external_correction() {
    for encrypted in [false, true] {
        check_keyboard_correction(encrypted);
    }
}

fn check_keyboard_correction(encrypted: bool) {
    use egui::accesskit::Role;
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    let open = || {
        if encrypted {
            Command::OpenEncrypted
        } else {
            Command::OpenPlain
        }
    };
    if encrypted {
        ready(&mut engine);
    } else {
        ok(engine.execute(open()));
    }
    let saved = ok(engine.execute(Command::SaveNote(
        NoteFormat::Text,
        Some(NonEmptyText::new("晴洲轮渡").unwrap()),
        "上午九点".into(),
    )));
    let view = saved.view.unwrap();
    let lineage = view.selected_lineage_id().unwrap().clone();
    let source = view.selected_source_id().unwrap().clone();
    let query = || Command::Search("晴洲轮渡".into());

    let mut harness = Harness::new();
    harness.context.enable_accesskit();
    let first = ok(engine.execute(query()));
    assert_eq!(first.recall_profile, Some(RecallProfile::HanPhraseV2));
    let hit = &first.view.as_ref().unwrap().search_results()[0];
    assert!(hit.title_only());
    let label = format!(
        "晴洲轮渡 · v1 · bytes {}..{}",
        hit.byte_start(),
        hit.byte_end()
    );
    harness.results.send(first).unwrap();
    let opened = ok(engine.execute(activate_result_from_keyboard(&mut harness, &label)));
    let excerpt = opened.view.as_ref().unwrap().selected_excerpt().unwrap();
    assert_eq!(excerpt.text, "上午九点");
    assert!(excerpt.result.title_only());
    harness.results.send(opened).unwrap();
    assert_focus(&mut harness, Role::Button, "View original");
    let read = enter(&mut harness);
    assert!(matches!(read, Command::OpenSearchSource(_, 0)));
    let original = ok(engine.execute(read));
    assert_eq!(
        original
            .original
            .as_ref()
            .unwrap()
            .params()
            .content
            .as_str(),
        "上午九点"
    );
    harness.results.send(original).unwrap();
    assert_focus(&mut harness, Role::Link, &label);

    let mut writer = fixture.engine();
    ok(writer.execute(open()));
    let update = ok(writer.execute(Command::CorrectNote(lineage, source, "下午三点出发".into())));
    let revised = update.view.unwrap().selected_source_id().unwrap().clone();
    let stale = ok(engine.execute(enter(&mut harness)));
    let refreshed = stale.view.as_ref().unwrap();
    assert!(refreshed.selected_excerpt().is_none());
    let current = &refreshed.search_results()[0];
    assert_eq!(current.source_id(), &revised);
    assert!(current.title_only());
    let label = format!(
        "晴洲轮渡 · v2 · bytes {}..{}",
        current.byte_start(),
        current.byte_end()
    );
    harness.results.send(stale).unwrap();
    assert_focus(&mut harness, Role::Link, &label);
    assert!(harness.app.state.original.is_none());
    // Moving away must not pin focus to the restored row. Tab can reach it again.
    let opened = ok(engine.execute(activate_result_from_keyboard(&mut harness, &label)));
    let excerpt = opened.view.as_ref().unwrap().selected_excerpt().unwrap();
    assert_eq!(excerpt.text, "下午三点出发");
    assert_eq!(excerpt.result.source_id(), &revised);
    assert!(excerpt.result.title_only());
    assert_eq!(
        (excerpt.byte_start, excerpt.byte_end),
        (0, "下午三点出发".len() as u64)
    );

    ok(engine.execute(Command::Delete));
    let mut reopened = fixture.engine();
    ok(reopened.execute(open()));
    let after = ok(reopened.execute(query()));
    assert_eq!(after.recall_profile, Some(RecallProfile::HanPhraseV2));
    assert!(after.view.unwrap().search_results().is_empty());
}

#[test]
fn keyboard_returns_to_the_query_when_the_hit_disappears_but_another_title_matches() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ok(engine.execute(Command::OpenPlain));
    for body in ["对照记录", "当前记录"] {
        ok(engine.execute(Command::SaveNote(
            NoteFormat::Text,
            Some(NonEmptyText::new("晴洲轮渡").unwrap()),
            body.into(),
        )));
    }
    let mut harness = Harness::new();
    harness.context.enable_accesskit();
    harness.app.search_query = "晴洲轮渡".into();
    let found = ok(engine.execute(Command::Search("晴洲轮渡".into())));
    let hit = &found.view.as_ref().unwrap().search_results()[0];
    let lineage = hit.lineage_id().clone();
    let label = format!("晴洲轮渡 · v1 · bytes 0..{}", hit.byte_end());
    harness.results.send(found).unwrap();
    let mut writer = fixture.engine();
    ok(writer.execute(Command::OpenPlain));
    ok(writer.execute(Command::SelectLineage(lineage.clone())));
    ok(writer.execute(Command::Delete));
    let stale = ok(engine.execute(activate_result_from_keyboard(&mut harness, &label)));
    let remaining = stale.view.as_ref().unwrap().search_results();
    assert_eq!(remaining.len(), 1);
    assert_ne!(remaining[0].lineage_id(), &lineage);
    harness.results.send(stale).unwrap();
    harness.frame(false, vec![]).drop_without_applying_deltas();
    assert!(harness.context.text_edit_focused());
    assert!(matches!(enter(&mut harness), Command::Search(_)));
}
