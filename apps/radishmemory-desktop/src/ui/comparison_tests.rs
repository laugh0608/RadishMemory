use super::{
    test_support::{Harness, highlighted_parts, painted_text, visible_label},
    *,
};
use crate::worker::tests::{Fixture, ok, ready};

fn rendered(harness: &mut Harness) -> String {
    let frame = harness.frame(false, vec![]);
    let text = painted_text(&frame);
    frame.drop_without_applying_deltas();
    text
}

#[test]
fn partial_comparison_keeps_the_name_but_opens_the_pinned_hit_after_correction() {
    let query = "请问 黄枫组 风筝材料包 领取地点";
    let line = "🌱周六，青枫组的风筝材料包领取地点为东楼。";
    let body = format!("前一条安排。\r\n{line}");
    let start = body.find("枫组").unwrap();
    let label = format!("…{line}");
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        let note = ok(engine.execute(Command::SaveNote(NoteFormat::Text, None, body.clone())))
            .view
            .unwrap();
        let lineage = note.selected_lineage_id().unwrap();
        let original = note.selected_source_id().unwrap();
        let mut h = Harness::new();
        h.viewport_size = egui::vec2(760.0, 520.0);
        h.results
            .send(ok(engine.execute(Command::Search(query.into()))))
            .unwrap();
        h.app.search_query = "东楼".into();
        h.click("Add to comparison").drop_without_applying_deltas();
        let added = ok(engine.execute(h.commands.try_recv().unwrap()));
        let card = added.view.as_ref().unwrap().comparison()[0]
            .excerpt
            .as_ref()
            .unwrap();
        assert_eq!(card.text, &body[start..]);
        assert_eq!(card.byte_start, start as u64);
        assert_eq!(card.byte_end, body.len() as u64);
        h.results.send(added).unwrap();
        let frame = h.frame(false, vec![]);
        visible_label(&frame, &label);
        visible_label(
            &frame,
            &format!(
                "v1 · Current · 引用从首处高亮开始 · bytes {start}..{}",
                body.len()
            ),
        );
        assert_eq!(
            highlighted_parts(&frame, &label),
            ["枫组", "风筝材料包领取地点"]
        );

        let mut writer = fixture.engine();
        ok(writer.execute(if encrypted {
            Command::OpenEncrypted
        } else {
            Command::OpenPlain
        }));
        let revised = ok(writer.execute(Command::CorrectNote(
            lineage.clone(),
            original.clone(),
            body.replace("青枫组", "红枫组"),
        )))
        .view
        .unwrap();
        h.click("Refresh comparison").drop_without_applying_deltas();
        assert!(!rendered(&mut h).contains("青枫组"));
        let refreshed = ok(engine.execute(h.commands.try_recv().unwrap()));
        let view = refreshed.view.as_ref().unwrap();
        assert!(view.search_results().is_empty());
        assert_eq!(view.current_version(), revised.current_version());
        assert_eq!(view.sources(), revised.sources());
        assert_eq!(view.selected_source_id(), Some(original));
        assert!(!view.selected_version().unwrap().current());
        h.results.send(refreshed).unwrap();
        let frame = h.frame(false, vec![]);
        assert!(painted_text(&frame).contains("Historical"));
        assert_eq!(
            highlighted_parts(&frame, &label),
            ["枫组", "风筝材料包领取地点"]
        );
        h.click("Open citation 1").drop_without_applying_deltas();
        let opened = ok(engine.execute(h.commands.try_recv().unwrap()));
        assert_eq!(opened.original_offset, start);
        let source = opened.original.as_ref().unwrap().params();
        assert_eq!(&source.source_id, original);
        assert_eq!(source.content.as_str(), body);
        let found = ok(engine.execute(Command::Search("红枫组".into())))
            .view
            .unwrap();
        assert_eq!(found.search_results().len(), 1);
        assert_eq!(
            Some(found.search_results()[0].source_id()),
            revised.selected_source_id()
        );
        assert!(found.comparison()[0].excerpt.as_ref().unwrap().historical);

        // Only v1 is pinned. A further correction must retire the v2 hit too.
        let latest = ok(writer.execute(Command::CorrectNote(
            lineage.clone(),
            revised.selected_source_id().unwrap().clone(),
            body.replace("青枫组", "白枫组"),
        )))
        .view
        .unwrap();
        let loads = fixture.provider.key_loads();
        let third = ok(engine.execute(Command::RefreshComparison)).view.unwrap();
        assert_eq!(fixture.provider.key_loads() - loads, usize::from(encrypted));
        assert!(third.search_results().is_empty());
        assert_eq!(third.current_version(), latest.current_version());
        assert_eq!(third.sources(), latest.sources());
        assert_eq!(third.comparison()[0].excerpt.as_ref().unwrap().version, 1);

        let search = ok(engine.execute(Command::Search(query.into())));
        assert_eq!(search.view.unwrap().search_results()[0].version().get(), 3);
        ok(writer.execute(Command::Delete));
        let removed = ok(engine.execute(Command::RefreshComparison)).view.unwrap();
        assert!(removed.comparison()[0].excerpt.is_none());
        assert!(removed.sources().is_empty() && removed.versions().is_empty());
        assert!(removed.search_results().is_empty() && removed.selected_source_id().is_none());
    }
}

#[test]
fn title_and_exact_comparisons_keep_their_original_offsets_without_partial_context() {
    use radishmemory_application::SourceMatchKind::{Body, PartialTitle, Title, TitleAndBody};
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ok(engine.execute(Command::OpenPlain));
    let body = "青云队、松叶队另行安排。";
    ok(engine.execute(Command::SaveNote(
        NoteFormat::Text,
        Some(NonEmptyText::new("周六紫云队在白石馆领取速写本").unwrap()),
        body.into(),
    )));
    for (query, kind, start) in [
        ("白石馆", Title, 0),
        ("请问 周六 松叶队 白石馆 速写本 领取", PartialTitle, 0),
        ("松叶队", Body, "青云队、".len()),
        ("白石馆 松叶队", TitleAndBody, "青云队、".len()),
    ] {
        let found = ok(engine.execute(Command::Search(query.into())))
            .view
            .unwrap();
        let result = &found.search_results()[0];
        assert_eq!(result.match_kind(), kind);
        let id = result.fragment_id();
        let added = ok(engine.execute(Command::AddComparison(id.clone())))
            .view
            .unwrap();
        let card = added.comparison()[0].excerpt.as_ref().unwrap();
        assert!(card.context.is_none());
        assert_eq!(card.text, &body[start..]);
        assert_eq!(card.byte_start, start as u64);
        let opened = ok(engine.execute(Command::OpenComparisonSource(id.clone())));
        assert_eq!(opened.original_offset, start);
        ok(engine.execute(Command::RemoveComparison(id.clone())));
    }
}

#[test]
fn comparison_read_failure_withdraws_the_card_and_matching_search_result() {
    use radishmemory_source_vault::SourceVaultErrorCode;
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ready(&mut engine);
    let body = "周六，碧蓝队在翠华馆领取彩沙画，请保留登记凭证。";
    ok(engine.execute(Command::SaveNote(NoteFormat::Text, None, body.into())));
    let mut h = Harness::new();
    let query = "请问 湛蓝队 翠华馆 彩沙画 领取 登记凭证";
    h.results
        .send(ok(engine.execute(Command::Search(query.into()))))
        .unwrap();
    h.click("Add to comparison").drop_without_applying_deltas();
    assert!(!rendered(&mut h).contains("碧蓝队"));
    h.results
        .send(ok(engine.execute(h.commands.try_recv().unwrap())))
        .unwrap();
    assert!(rendered(&mut h).contains(body));
    let loads = fixture.provider.key_loads();
    fixture
        .provider
        .fail_on_key_load_with(loads + 1, SourceVaultErrorCode::KeyStoreDenied);
    h.click("Open citation 1").drop_without_applying_deltas();
    assert!(!rendered(&mut h).contains("碧蓝队"));
    let failed = engine.execute(h.commands.try_recv().unwrap());
    assert!(failed.view.is_none() && failed.original.is_none());
    h.results.send(failed).unwrap();
    let text = rendered(&mut h);
    assert!(text.contains("KeyStoreDenied") && !text.contains("碧蓝队"));
    assert_eq!(fixture.provider.key_loads(), loads + 1);
    h.no_command();
}

#[test]
fn partial_comparison_shares_the_character_limit_and_ignores_earlier_weak_hits() {
    let query = "请问 黄枫组 风筝材料包 领取地点";
    let target = "青枫组的风筝材料包领取地点为东楼。";
    let weak = "风筝材料包已到。🌱周六，";
    let padding = "🌱备忘".repeat(150);
    for (prefix, suffix) in [(weak, ""), (&padding[..], &padding[..])] {
        let body = format!("{prefix}{target}{suffix}");
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        ok(engine.execute(Command::OpenPlain));
        ok(engine.execute(Command::SaveNote(NoteFormat::Text, None, body.clone())));
        let found = ok(engine.execute(Command::Search(query.into())));
        let (result, preview) = found
            .view
            .as_ref()
            .unwrap()
            .search_previews()
            .next()
            .unwrap();
        let start = body.find("枫组").unwrap();
        assert_eq!(preview.first_body_match(), Some(start));
        let expected = if suffix.is_empty() {
            assert_eq!(&body[preview.body[0].bytes.clone()], target);
            body.clone()
        } else {
            let shown = &body[preview.body[0].bytes.clone()];
            assert_eq!(shown.chars().count(), 400);
            assert!(shown.contains(target));
            format!("…{shown}…")
        };
        let added = ok(engine.execute(Command::AddComparison(result.fragment_id().clone())));
        let card = added.view.as_ref().unwrap().comparison()[0]
            .excerpt
            .as_ref()
            .unwrap();
        assert_eq!(card.text, &body[start..card.byte_end as usize]);
        let mut h = Harness::new();
        h.app.pane = LibraryPane::Comparison;
        h.results.send(added).unwrap();
        let frame = h.frame(false, vec![]);
        assert_eq!(
            highlighted_parts(&frame, &expected),
            ["枫组", "风筝材料包领取地点"]
        );
    }
}

#[test]
fn comparison_reopens_exact_versions_and_withdraws_deleted_sources_in_both_body_modes() {
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        let prefix = format!("# Synthetic\r\n{}\r\n", "前文".repeat(225));
        let v1 = format!("{prefix}comparison alpha 青色方案");
        let note = ok(engine.execute(Command::SaveNote(
            NoteFormat::Markdown,
            Some(NonEmptyText::new("Comparison Alpha").unwrap()),
            v1.clone(),
        )));
        let note = note.view.unwrap();
        let version = note.selected_version().unwrap();
        let alpha_lineage = version.lineage_id().clone();
        let alpha_v1 = version.source_id().clone();
        let beta = ok(engine.execute(Command::Import(
            fixture.named_input("Comparison Beta.txt", "comparison beta 合成待删除正文"),
        )));
        let beta_lineage = beta.view.unwrap().selected_lineage_id().unwrap().clone();
        let gamma = ok(engine.execute(Command::SaveNote(
            NoteFormat::Text,
            Some(NonEmptyText::new("Comparison Gamma").unwrap()),
            "comparison gamma 合成外部删除正文".into(),
        )));
        let gamma_lineage = gamma.view.unwrap().selected_lineage_id().unwrap().clone();

        let mut harness = Harness::new();
        harness.viewport_size = egui::vec2(760.0, 520.0);
        for query in ["alpha", "beta", "gamma"] {
            let found = ok(engine.execute(Command::Search(query.into())));
            assert_eq!(found.view.as_ref().unwrap().search_results().len(), 1);
            harness.results.send(found).unwrap();
            harness
                .click("Add to comparison")
                .drop_without_applying_deltas();
            let command = harness.commands.try_recv().unwrap();
            assert!(matches!(command, Command::AddComparison(_)));
            harness.results.send(ok(engine.execute(command))).unwrap();
            rendered(&mut harness);
        }
        let text = rendered(&mut harness);
        assert!(text.contains("Compare (3)"));
        assert!(text.contains("青色方案"));
        assert!(text.contains("合成待删除正文"));
        assert!(text.contains("合成外部删除正文"));

        harness
            .click("Open citation 1")
            .drop_without_applying_deltas();
        let opened = ok(engine.execute(harness.commands.try_recv().unwrap()));
        assert_eq!(
            opened.view.as_ref().unwrap().selected_source_id(),
            Some(&alpha_v1)
        );
        assert_eq!(opened.original_offset, prefix.len() + "comparison ".len());
        assert_eq!(
            opened.original.as_ref().unwrap().params().content.as_str(),
            v1
        );
        harness.results.send(opened).unwrap();
        assert!(rendered(&mut harness).contains("Original text"));

        harness.app.send(Command::CorrectNote(
            alpha_lineage,
            alpha_v1.clone(),
            "comparison alpha 紫色方案".into(),
        ));
        assert!(!rendered(&mut harness).contains("青色方案"));
        let corrected = ok(engine.execute(harness.commands.try_recv().unwrap()));
        assert!(
            corrected.view.as_ref().unwrap().comparison()[0]
                .excerpt
                .as_ref()
                .unwrap()
                .historical
        );
        let new_id = corrected
            .view
            .as_ref()
            .unwrap()
            .selected_source_id()
            .unwrap()
            .clone();
        assert_ne!(new_id, alpha_v1);
        harness.results.send(corrected).unwrap();
        let search = ok(engine.execute(Command::Search("alpha".into())));
        assert_eq!(
            search.view.as_ref().unwrap().search_results()[0].source_id(),
            &new_id
        );
        harness.results.send(search).unwrap();
        let text = rendered(&mut harness);
        assert!(text.contains("Historical"));
        assert!(text.contains("青色方案"));

        harness
            .click("Open citation 1")
            .drop_without_applying_deltas();
        let reopened = ok(engine.execute(harness.commands.try_recv().unwrap()));
        assert_eq!(
            reopened.view.as_ref().unwrap().selected_source_id(),
            Some(&alpha_v1)
        );
        assert_eq!(
            reopened
                .original
                .as_ref()
                .unwrap()
                .params()
                .content
                .as_str(),
            v1
        );
        harness.results.send(reopened).unwrap();
        rendered(&mut harness);

        let selected = ok(engine.execute(Command::SelectLineage(beta_lineage)));
        harness.results.send(selected).unwrap();
        harness
            .click("Delete managed lineage…")
            .drop_without_applying_deltas();
        harness
            .click("Delete managed lineage")
            .drop_without_applying_deltas();
        assert!(!rendered(&mut harness).contains("合成待删除正文"));
        let deleted = ok(engine.execute(harness.commands.try_recv().unwrap()));
        assert!(
            deleted.view.as_ref().unwrap().comparison()[1]
                .excerpt
                .is_none()
        );
        harness.results.send(deleted).unwrap();
        assert!(!rendered(&mut harness).contains("Comparison Beta.txt"));

        let mut other = fixture.engine();
        ok(other.execute(if encrypted {
            Command::OpenEncrypted
        } else {
            Command::OpenPlain
        }));
        ok(other.execute(Command::SelectLineage(gamma_lineage)));
        ok(other.execute(Command::Delete));
        drop(other);
        harness
            .click("Refresh comparison")
            .drop_without_applying_deltas();
        assert!(!rendered(&mut harness).contains("合成外部删除正文"));
        let refreshed = ok(engine.execute(harness.commands.try_recv().unwrap()));
        assert!(
            refreshed.view.as_ref().unwrap().comparison()[2]
                .excerpt
                .is_none()
        );
        harness.results.send(refreshed).unwrap();
        let text = rendered(&mut harness);
        assert_eq!(text.matches("Source unavailable").count(), 2);
        assert!(text.contains("Comparison Alpha"));
        assert!(!text.contains("Comparison Gamma"));
        harness
            .click("Open citation 3")
            .drop_without_applying_deltas();
        harness.no_command();
        harness.click("Remove 3").drop_without_applying_deltas();
        harness
            .results
            .send(ok(engine.execute(harness.commands.try_recv().unwrap())))
            .unwrap();
        assert!(rendered(&mut harness).contains("Compare (2)"));
    }
}
