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
                assert_eq!(preview.unmatched_phrases, missing.as_slice(), "{query}");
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
fn close_terms_and_missing_requirements_stay_visible_together() {
    use radishmemory_application::RecallProfile;
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        ok(engine.execute(Command::SaveNote(
            NoteFormat::Text,
            Some(NonEmptyText::new("🌱青云队加急安排").unwrap()),
            "紫云队在白石馆领取速写本，请带好登记凭条和通行凭证。".into(),
        )));
        let mut h = Harness::new();
        h.viewport_size = egui::vec2(760.0, 520.0);
        for (profile, query, expected) in [
            (
                RecallProfile::HanPhraseV2,
                "请问 青云队 白石馆 速写本 领取",
                "正文部分匹配 · 标题含「青云队」，预览中没有「请问」",
            ),
            (
                RecallProfile::HanPhraseV2,
                "紫云队 白石馆 手写本 领取 周五",
                "正文部分匹配 · 预览中没有「手写本」和「周五」",
            ),
            (
                RecallProfile::HanPhraseV2,
                "周五 青石馆 手写本 紫云队 领取 登记凭条",
                "正文部分匹配 · 预览中没有「青石馆」和「周五」",
            ),
            (
                RecallProfile::HanPhraseV2,
                "加急 紫云队 青石馆 速写本 领取",
                "正文部分匹配 · 预览中没有「青石馆」，标题含「加急」",
            ),
            // 登记凭证 has literal pairs in two places, but no exact match.
            (
                RecallProfile::HanPhraseV2,
                "加急 青云队 白石馆 速写本 领取 登记凭证",
                "正文部分匹配 · 标题含「青云队」和「加急」，请核对原文",
            ),
            (
                RecallProfile::HanPhraseV1,
                "请问 青云队 白石馆 速写本 领取",
                "正文部分匹配 · 预览中没有「青云队」和「请问」",
            ),
        ] {
            if profile == RecallProfile::HanPhraseV1 {
                ok(engine.execute(Command::ChangeRecallProfile(profile)));
            }
            let found = ok(engine.execute(Command::Search(query.into())));
            assert_eq!(found.recall_profile, Some(profile));
            assert_eq!(found.view.as_ref().unwrap().search_results().len(), 1);
            h.results.send(found).unwrap();
            h.app.search_query = "未提交的改写".into();
            let frame = h.frame(false, vec![]);
            visible_label(&frame, expected);
            assert_eq!(painted_text(&frame).matches("部分匹配 · ").count(), 1);
            h.no_command();
        }
    }
}

#[test]
fn same_day_results_explain_the_difference_for_each_note() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ok(engine.execute(Command::OpenPlain));
    for body in [
        "周六，湛蓝队在翠华馆领取彩沙画，请保留登记凭证。",
        "周六，碧蓝队在翠华馆领取彩沙画，请保留登记凭证。",
        "周六，湛蓝队在翠华馆领取彩沙盒，请保留登记凭证。",
        "周六，湛蓝队在翠华楼领取彩沙画，请保留登记凭证。",
        "周五，蔚蓝队在翠华馆领取彩沙画，请保留登记凭证。",
    ] {
        ok(engine.execute(Command::SaveNote(NoteFormat::Text, None, body.into())));
    }
    for group in ["湛蓝队", "蔚蓝队"] {
        let query = format!("请问 周六 {group} 彩沙画 翠华馆 领取 登记凭证");
        let found = ok(engine.execute(Command::Search(query.as_str().into())));
        let view = found.view.as_ref().unwrap();
        assert_eq!(view.search_results().len(), 4);
        for (rank, (hit, preview)) in view.search_previews().enumerate() {
            let text = hit.content().as_str();
            assert!(hit.match_kind().is_partial() && text.starts_with("周六"));
            let differing = [group, "彩沙画", "翠华馆"]
                .into_iter()
                .find(|w| !text.contains(w));
            if let Some(word) = differing {
                assert_eq!(preview.unmatched_phrases, [word, "请问"], "{text}");
            } else {
                assert_eq!(rank, 0);
                assert_eq!(preview.unmatched_phrases, ["请问"]);
            }
        }
    }
}

#[test]
fn a_partial_title_does_not_deny_words_visible_in_the_body() {
    use radishmemory_application::SourceMatchKind;
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ok(engine.execute(Command::OpenPlain));
    let body = "青云队、松叶队另行安排。";
    ok(engine.execute(Command::SaveNote(
        NoteFormat::Text,
        Some(NonEmptyText::new("周六紫云队在白石馆领取速写本").unwrap()),
        body.into(),
    )));
    let mut h = Harness::new();
    h.viewport_size = egui::vec2(760.0, 520.0);
    for (query, expected) in [
        (
            "请问 周六 松叶队 白石馆 速写本 领取",
            "标题部分匹配 · 标题不含「松叶队」",
        ),
        (
            "请问 青云队 白石馆 速写本 领取",
            "标题部分匹配 · 标题不含「青云队」和「请问」",
        ),
    ] {
        let found = ok(engine.execute(Command::Search(query.into())));
        let (hit, preview) = found
            .view
            .as_ref()
            .unwrap()
            .search_previews()
            .next()
            .unwrap();
        assert_eq!(hit.match_kind(), SourceMatchKind::PartialTitle);
        assert!(!results::has_line_link(hit, preview));
        h.results.send(found).unwrap();
        let frame = h.frame(false, vec![]);
        visible_label(&frame, body);
        visible_label(&frame, expected);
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
