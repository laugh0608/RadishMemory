use super::{
    test_support::{Harness, label_position, painted_text, visible_label},
    *,
};
use crate::worker::tests::{Fixture, ok, ready};

const MISS: &str = "未找到匹配的资料";
const SPLIT: &str = "试试用空格分开关键词，去掉不必要的描述。";
const CHECK: &str = "请核对关键词，保留名称、日期等必要条件。";

#[test]
fn search_miss_guidance_follows_the_submitted_query_without_rewriting_it() {
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        for group in ["白鹭组", "木槿组", "雨燕组", "青枫组"] {
            ok(engine.execute(Command::SaveNote(
                NoteFormat::Text,
                None,
                format!("松汀风筝节现场交接单\n周六，{group}的风筝材料包领取地点为西门。"),
            )));
        }
        ok(engine.execute(Command::SaveNote(
            NoteFormat::Text,
            None,
            "芦苇组的叶片标本册在西侧领取。".into(),
        )));
        let mut h = Harness::new();
        h.viewport_size = egui::vec2(760.0, 520.0);
        h.results
            .send(ok(engine.execute(Command::Refresh)))
            .unwrap();
        assert!(!painted_text(&h.frame(false, vec![])).contains(MISS));

        for (query, count, hint, missing) in [
            ("松汀风筝节周六发放风筝材料包", 0, Some(SPLIT), None),
            ("松汀风筝节 周六 风筝材料包", 4, None, None),
            ("松汀风筝节 周六 风筝材料包 海棠组", 0, Some(CHECK), None),
            ("海棠组的风筝材料包领取地点", 4, None, Some("海棠")),
            ("周六 黄枫组 风筝材料包", 4, None, Some("黄枫组")),
            ("周五 芦苇组 叶片标本册", 1, None, Some("周五")),
            ("周五 雨燕组 风筝材料包", 0, Some(CHECK), None),
            ("周六 雨燕组 风筝材料包", 1, None, None),
            (" 　", 0, None, None),
        ] {
            h.app.search_query = query.into();
            assert!(!painted_text(&h.frame(false, vec![])).contains(MISS));
            h.click("Search").drop_without_applying_deltas();
            let command = h.commands.try_recv().unwrap();
            assert!(
                matches!(&command, Command::Search(q) if q.text == query && q.filters == SourceSearchFilters::default())
            );
            assert!(!painted_text(&h.frame(false, vec![])).contains(MISS));
            let found = ok(engine.execute(command));
            let view = found.view.as_ref().unwrap();
            assert_eq!(view.search_results().len(), count, "{query}");
            for (hit, preview) in view.search_previews() {
                assert_eq!(hit.match_kind().is_partial(), missing.is_some(), "{query}");
                assert_eq!(preview.unmatched_phrase.as_deref(), missing, "{query}");
            }
            h.results.send(found).unwrap();
            let frame = h.frame(false, vec![]);
            let text = painted_text(&frame);
            assert_eq!(text.contains(MISS), hint.is_some());
            assert_eq!(text.contains("正文部分匹配"), missing.is_some());
            if let Some(word) = missing {
                visible_label(&frame, &format!("正文部分匹配 · 预览中没有「{word}」"));
            }
            if let Some(hint) = hint {
                visible_label(&frame, MISS);
                visible_label(&frame, hint);
                assert!(label_position(&frame, hint).y < label_position(&frame, "Sources").y);
            }
            assert_eq!(h.app.search_query, query);
            h.no_command();
        }
    }
}

#[test]
fn a_partial_body_hit_identifies_a_missing_phrase_highlighted_in_the_title() {
    use radishmemory_application::{RecallProfile, SourceMatchKind};
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ok(engine.execute(Command::OpenPlain));
    ok(engine.execute(Command::SaveNote(
        NoteFormat::Text,
        Some(NonEmptyText::new("🌱香樟组安排").unwrap()),
        "摄影器材的归还地点为东楼。".into(),
    )));
    let mut h = Harness::new();
    h.viewport_size = egui::vec2(760.0, 520.0);
    for (profile, group, title_contains_group) in [
        (RecallProfile::HanPhraseV2, "香樟组", true),
        (RecallProfile::HanPhraseV2, "香樟队", false),
        (RecallProfile::HanPhraseV1, "香樟组", false),
    ] {
        if profile == RecallProfile::HanPhraseV1 {
            ok(engine.execute(Command::ChangeRecallProfile(profile)));
        }
        let query = format!("请问 {group} 摄影器材 归还地点");
        let found = ok(engine.execute(Command::Search(query.as_str().into())));
        assert_eq!(found.recall_profile, Some(profile));
        let hits = found.view.as_ref().unwrap().search_results();
        assert_eq!(hits.len(), 1);
        assert!(matches!(
            hits[0].match_kind(),
            SourceMatchKind::PartialBody { .. }
        ));
        h.results.send(found).unwrap();
        // Editing the input does not alter the submitted result's explanation.
        h.app.search_query = "白杨组".into();
        let frame = h.frame(false, vec![]);
        let in_title = format!("正文部分匹配 · 标题含「{group}」，请核对原文");
        let missing = format!("正文部分匹配 · 预览中没有「{group}」");
        let (shown, hidden) = if title_contains_group {
            (in_title, missing)
        } else {
            (missing, in_title)
        };
        visible_label(&frame, &shown);
        assert!(!painted_text(&frame).contains(&hidden));
        h.no_command();
    }
}

#[test]
fn search_miss_guidance_respects_filters_and_withdraws_on_failed_search() {
    use radishmemory_source_vault::SourceVaultErrorCode;
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ready(&mut engine);
    let saved = ok(engine.execute(Command::SaveNote(NoteFormat::Text, None, "周六交接".into())));
    let mut h = Harness::new();
    h.viewport_size = egui::vec2(760.0, 520.0);
    h.results.send(saved).unwrap();
    h.app.search_query = "  周六交接　".into();
    h.click("All sources").drop_without_applying_deltas();
    h.click("Imported files").drop_without_applying_deltas();
    let command = h.commands.try_recv().unwrap();
    let filters = SourceSearchFilters {
        entry: Some(SourceEntry::FileImport),
        ..Default::default()
    };
    assert!(
        matches!(&command, Command::Search(q) if q.text == "  周六交接　" && q.filters == filters)
    );
    let found = ok(engine.execute(command));
    assert!(found.view.as_ref().unwrap().search_results().is_empty());
    h.results.send(found).unwrap();
    let frame = h.frame(false, vec![]);
    visible_label(&frame, "当前筛选下未找到匹配的资料");
    visible_label(&frame, SPLIT);
    assert_eq!(h.app.search_query, "  周六交接　");
    assert_eq!(h.app.search_filters, filters);
    h.no_command();
    h.app.search_filters = SourceSearchFilters::default();
    assert!(!painted_text(&h.frame(false, vec![])).contains(MISS));
    h.app.search_filters = filters;
    let retry = h.click("Search");
    assert!(!painted_text(&retry).contains(MISS));
    fixture.provider.fail_on_key_load_with(
        fixture.provider.key_loads() + 1,
        SourceVaultErrorCode::KeyStoreDenied,
    );
    let failed = engine.execute(h.commands.try_recv().unwrap());
    assert!(failed.error.is_some() && failed.view.is_none());
    h.results.send(failed).unwrap();
    let error = painted_text(&h.frame(false, vec![]));
    assert!(error.contains("KeyStoreDenied") && !error.contains(MISS));
    h.no_command();
}

#[test]
fn labeled_search_precedes_the_catalog_and_submits_with_enter() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ok(engine.execute(Command::OpenPlain));
    let library = ok(engine.execute(Command::SaveNote(
        NoteFormat::Text,
        None,
        "河岸档案已归档".into(),
    )));

    let mut harness = Harness::new();
    harness.viewport_size = egui::vec2(760.0, 520.0);
    harness.results.send(library).unwrap();
    let initial = harness.frame(false, vec![]);
    let label = label_position(&initial, "Search sources");
    let field = label_position(&initial, "Search titles and text");
    let submit = label_position(&initial, "Search");
    let catalog = label_position(&initial, "Sources");
    assert!(label.x < field.x && field.x < submit.x);
    assert!(submit.x < harness.viewport_size.x && submit.y < catalog.y);
    initial.drop_without_applying_deltas();

    harness
        .click("Search titles and text")
        .drop_without_applying_deltas();
    let filled = harness.frame(false, vec![egui::Event::Text("河岸档案".into())]);
    label_position(&filled, "Search sources");
    filled.drop_without_applying_deltas();
    harness.no_command();
    harness
        .frame(
            false,
            vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        )
        .drop_without_applying_deltas();

    let command = harness.commands.try_recv().unwrap();
    let Command::Search(query) = &command else {
        panic!("Enter must submit a search");
    };
    assert_eq!(query.text, "河岸档案");
    assert_eq!(query.filters, SourceSearchFilters::default());
    let searched = ok(engine.execute(command));
    assert_eq!(searched.view.unwrap().search_results().len(), 1);
    harness.no_command();
}

#[test]
fn search_filters_combine_and_clear_stale_results_in_both_body_modes() {
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        let body = "synthetic orchard";
        let imported =
            ok(engine.execute(Command::Import(fixture.named_input("orchard.txt", body))));
        let imported_id = imported.view.unwrap().selected_source_id().unwrap().clone();
        ok(engine.execute(Command::SaveNote(
            NoteFormat::Text,
            Some(NonEmptyText::new("Plain note").unwrap()),
            body.into(),
        )));
        let markdown = ok(engine.execute(Command::SaveNote(
            NoteFormat::Markdown,
            Some(NonEmptyText::new("Markdown note").unwrap()),
            body.into(),
        )));
        let markdown_id = markdown.view.unwrap().selected_source_id().unwrap().clone();

        let mut harness = Harness::new();
        harness.viewport_size = egui::vec2(760.0, 520.0);
        let mut state = ok(engine.execute(Command::Search("orchard".into())));
        assert_eq!(state.view.as_ref().unwrap().search_results().len(), 3);
        harness.app.search_query = "orchard".into();

        for (menu, selection, entry, media_type, saved_within, expected) in [
            (
                "All sources",
                "Imported files",
                Some(SourceEntry::FileImport),
                None,
                None,
                Some(&imported_id),
            ),
            (
                "All formats",
                "Markdown",
                Some(SourceEntry::FileImport),
                Some(MediaType::TextMarkdown),
                None,
                None,
            ),
            (
                "Imported files",
                "In-app notes",
                Some(SourceEntry::Note),
                Some(MediaType::TextMarkdown),
                None,
                Some(&markdown_id),
            ),
            (
                "Any save time",
                "Last 24 hours",
                Some(SourceEntry::Note),
                Some(MediaType::TextMarkdown),
                Some(SourceSavedWithin::Day),
                Some(&markdown_id),
            ),
        ] {
            harness.results.send(state).unwrap();
            harness.click(menu).drop_without_applying_deltas();
            harness.no_command();
            harness.click(selection).drop_without_applying_deltas();
            let view = harness.app.controller.as_ref().unwrap();
            assert!(view.search_results().is_empty());
            assert!(view.selected_excerpt().is_none());
            let command = harness.commands.try_recv().unwrap();
            let Command::Search(query) = &command else {
                panic!("expected filtered search")
            };
            assert_eq!(query.text, "orchard");
            assert_eq!(
                query.filters,
                SourceSearchFilters {
                    entry,
                    media_type,
                    saved_within
                }
            );
            state = ok(engine.execute(command));
            let hits = state.view.as_ref().unwrap().search_results();
            assert_eq!(
                hits.iter().map(|hit| hit.source_id()).collect::<Vec<_>>(),
                expected.into_iter().collect::<Vec<_>>()
            );
        }
    }
}
