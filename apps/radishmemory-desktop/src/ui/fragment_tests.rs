use super::{
    test_support::{Harness, painted_text},
    *,
};
use crate::worker::tests::{Fixture, ok, ready};
use radishmemory_application::DeletionOverallStatus;

fn note(title: &str, body: &str) -> Command {
    Command::SaveNote(
        NoteFormat::Text,
        Some(NonEmptyText::new(title).unwrap()),
        body.into(),
    )
}

fn search(harness: &mut Harness, query: &str) -> Command {
    harness.app.search_query = query.into();
    harness.click("Search").drop_without_applying_deltas();
    harness.commands.try_recv().unwrap()
}

fn click_citation(harness: &mut Harness, snapshot: Snapshot) -> Command {
    let result = &snapshot.view.as_ref().unwrap().search_results()[0];
    let link = format!(
        "{} · v{} · bytes {}..{}",
        result.title().unwrap().as_str(),
        result.version().get(),
        result.byte_start(),
        result.byte_end()
    );
    harness.results.send(snapshot).unwrap();
    harness.click(&link).drop_without_applying_deltas();
    harness.commands.try_recv().unwrap()
}

fn visible_text(harness: &mut Harness) -> String {
    let frame = harness.frame(false, vec![]);
    let text = painted_text(&frame);
    frame.drop_without_applying_deltas();
    text
}

fn assert_search_cleared(harness: &mut Harness, previous_text: &str) {
    let text = visible_text(harness);
    assert!(!text.contains(previous_text));
    assert!(!text.contains("Source fragment"));
    let view = harness.app.controller.as_ref().unwrap();
    assert!(view.search_results().is_empty());
    assert!(view.selected_excerpt().is_none());
}

#[test]
fn search_citation_opens_a_late_fragment_and_withdraws_stale_text_in_both_body_modes() {
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        let opened = if encrypted {
            ready(&mut engine);
            ok(engine.execute(Command::Refresh))
        } else {
            ok(engine.execute(Command::OpenPlain))
        };
        let mut harness = Harness::new();
        harness.viewport_size = egui::vec2(760.0, 520.0);
        harness.results.send(opened).unwrap();
        let prefix = format!("\u{feff}# Synthetic\r\n{}\r\n", "前文".repeat(225));
        assert!(prefix.chars().count() > 400);
        let tail = "蓝色主题 first-tail-context\r\n";
        let body = format!("{prefix}{tail}");
        let imported = ok(engine.execute(Command::Import(
            fixture.named_input("fragment-v1.md", &body),
        )));
        let source = imported
            .view
            .as_ref()
            .unwrap()
            .selected_source_id()
            .unwrap()
            .clone();
        harness.results.send(imported).unwrap();
        let searched = ok(engine.execute(search(&mut harness, "蓝色主题")));
        let results = searched.view.as_ref().unwrap().search_results();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source_id(), &source);
        assert_eq!(results[0].version().get(), 1);
        assert_eq!(
            (results[0].byte_start(), results[0].byte_end()),
            (0, body.len() as u64)
        );
        assert_eq!(results[0].content().as_str().as_bytes(), body.as_bytes());
        let lineage = results[0].lineage_id().clone();
        let fragment = results[0].fragment_id().clone();
        // Editing the draft must not move the citation from the executed query.
        harness.app.search_query = "unsubmitted draft".into();
        let selected = ok(engine.execute(click_citation(&mut harness, searched)));
        let view = selected.view.as_ref().unwrap();
        assert_eq!(view.selected_source_id(), Some(&source));
        let excerpt = view.selected_excerpt().unwrap();
        assert_eq!(excerpt.result.fragment_id(), &fragment);
        assert_eq!(excerpt.byte_start, prefix.len() as u64);
        assert_eq!(excerpt.byte_end, body.len() as u64);
        assert_eq!(excerpt.text.as_bytes(), tail.as_bytes());
        harness.results.send(selected).unwrap();
        let text = visible_text(&mut harness);
        assert!(text.contains("Source fragment"));
        assert!(text.contains("蓝色主题 first-tail-context"));
        assert!(text.contains(&format!(
            "v1 · excerpt bytes {}..{}",
            prefix.len(),
            body.len()
        )));
        harness
            .click("Previous excerpt")
            .drop_without_applying_deltas();
        harness.no_command();
        let previous_end = harness
            .app
            .controller
            .as_ref()
            .unwrap()
            .selected_excerpt()
            .unwrap()
            .byte_end;
        assert_eq!(previous_end, prefix.len() as u64);
        harness.click("Next excerpt").drop_without_applying_deltas();
        harness.no_command();
        assert!(visible_text(&mut harness).contains("蓝色主题 first-tail-context"));

        // Update with an authorized picker result and keep the old text hidden
        // during the gap between command acceptance and the refreshed snapshot.
        let revised_tail = "café second-tail-context\r\n";
        let revised = format!("{prefix}{revised_tail}");
        harness.app.send(Command::Update(
            fixture.named_input("fragment-v2.md", &revised),
        ));
        assert_search_cleared(&mut harness, "first-tail-context");
        let updated = ok(engine.execute(harness.commands.try_recv().unwrap()));
        let view = updated.view.as_ref().unwrap();
        let current = view.selected_source_id().unwrap().clone();
        assert_ne!(current, source);
        assert_eq!(view.selected_version().unwrap().version().get(), 2);
        harness.results.send(updated).unwrap();
        assert_search_cleared(&mut harness, "first-tail-context");

        let old_query = ok(engine.execute(search(&mut harness, "蓝色主题")));
        assert!(old_query.view.as_ref().unwrap().search_results().is_empty());
        harness.results.send(old_query).unwrap();
        let searched = ok(engine.execute(search(&mut harness, "CAFE")));
        let results = searched.view.as_ref().unwrap().search_results();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source_id(), &current);
        assert_eq!(results[0].lineage_id(), &lineage);
        assert_ne!(results[0].fragment_id(), &fragment);
        assert_eq!(results[0].content().as_str().as_bytes(), revised.as_bytes());

        // This Unicode61 hit has no literal query occurrence. The exact
        // original bytes remain available through the fragment pager.
        let selected = ok(engine.execute(click_citation(&mut harness, searched)));
        let view = selected.view.as_ref().unwrap();
        let excerpt = view.selected_excerpt().unwrap();
        assert_eq!(excerpt.byte_start, 0);
        assert_eq!(excerpt.text.chars().count(), 400);
        assert_eq!(excerpt.result.source_id(), &current);
        let first_end = excerpt.byte_end;
        harness.results.send(selected).unwrap();
        harness.click("Next excerpt").drop_without_applying_deltas();
        harness.no_command();
        let excerpt = harness
            .app
            .controller
            .as_ref()
            .unwrap()
            .selected_excerpt()
            .unwrap();
        assert_eq!(excerpt.byte_start, first_end);
        assert!(excerpt.text.ends_with(revised_tail));
        assert!(visible_text(&mut harness).contains("café second-tail-context"));

        harness
            .click("Delete managed lineage…")
            .drop_without_applying_deltas();
        harness
            .click("Delete managed lineage")
            .drop_without_applying_deltas();
        assert_search_cleared(&mut harness, "second-tail-context");
        let command = harness.commands.try_recv().unwrap();
        assert!(matches!(command, Command::Delete));
        let deleted = ok(engine.execute(command));
        assert_eq!(
            deleted
                .last_deletion
                .as_ref()
                .unwrap()
                .params()
                .overall_status,
            DeletionOverallStatus::Completed
        );
        harness.results.send(deleted).unwrap();
        assert_search_cleared(&mut harness, "second-tail-context");
        let searched = ok(engine.execute(search(&mut harness, "CAFE")));
        assert!(searched.view.as_ref().unwrap().search_results().is_empty());
        harness.results.send(searched).unwrap();
        assert_search_cleared(&mut harness, "second-tail-context");

        let stale = engine.execute(Command::SelectResult(lineage, source, fragment));
        assert_eq!(
            stale.error.as_ref().unwrap().reason(),
            crate::DesktopErrorReason::SelectionInvalid
        );
        assert!(stale.view.is_none());
        harness.results.send(stale).unwrap();
        let text = visible_text(&mut harness);
        assert!(text.contains("Refresh the library and search again"));
        assert!(!text.contains("first-tail-context"));
        assert!(!text.contains("second-tail-context"));
        harness.click("Refresh").drop_without_applying_deltas();
        let refreshed = ok(engine.execute(harness.commands.try_recv().unwrap()));
        harness.results.send(refreshed).unwrap();
        assert_search_cleared(&mut harness, "second-tail-context");
    }
}

fn highlighted_parts<'a>(frame: &'a egui::FullOutput, label: &str) -> Vec<&'a str> {
    let job = frame
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::epaint::Shape::Text(text) if text.galley.text() == label => {
                Some(&text.galley.job)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing result: {label}"));
    job.sections
        .iter()
        .filter(|section| section.format.background != egui::Color32::TRANSPARENT)
        .map(|section| &job.text[section.byte_range.start.0..section.byte_range.end.0])
        .collect()
}

#[test]
fn new_libraries_highlight_submitted_terms_and_open_the_verified_late_hit() {
    use radishmemory_application::{RecallProfile, SourceMatchKind};
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        let title = "青屿灯展第二次联排志愿者集合通知";
        let prefix = "前文".repeat(225);
        let tail = "请到松风廊北门报到。";
        let body = format!("{prefix}{tail}");
        let link = format!("{title} · v1 · bytes 0..{}", body.len());
        let saved = ok(engine.execute(Command::SaveNote(
            NoteFormat::Text,
            Some(NonEmptyText::new(title).unwrap()),
            body.clone(),
        )));
        assert_eq!(saved.recall_profile, Some(RecallProfile::HanPhraseV2));
        let mut h = Harness::new();
        h.results.send(saved).unwrap();
        let title_hit = ok(engine.execute(search(&mut h, "青屿灯展 第二次联排")));
        h.results.send(title_hit).unwrap();
        h.frame(false, vec![]).drop_without_applying_deltas();
        let frame = h.frame(false, vec![]);
        assert_eq!(highlighted_parts(&frame, &link), ["青屿灯展第二次联排"]);
        assert!(painted_text(&frame).contains(&format!("{}…", "前文".repeat(200))));
        frame.drop_without_applying_deltas();
        let mixed = ok(engine.execute(search(&mut h, "青屿灯展 松风廊")));
        let hits = mixed.view.as_ref().unwrap().search_results();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].match_kind(), SourceMatchKind::TitleAndBody);
        assert_eq!(hits[0].content().as_str(), body);
        h.results.send(mixed).unwrap();
        h.frame(false, vec![]).drop_without_applying_deltas();
        h.app.search_query = "志愿者 v1 前文".into();
        let frame = h.frame(false, vec![]);
        assert!(painted_text(&frame).contains("Title + text match"));
        assert_eq!(highlighted_parts(&frame, &link), ["青屿灯展"]);
        let preview = format!("…{}请到松风廊北门报到。", "前文".repeat(15));
        assert_eq!(highlighted_parts(&frame, &preview), ["松风廊"]);
        frame.drop_without_applying_deltas();
        h.click("Add to comparison").drop_without_applying_deltas();
        let compared = ok(engine.execute(h.commands.try_recv().unwrap()));
        let card = compared.view.as_ref().unwrap().comparison()[0]
            .excerpt
            .as_ref()
            .unwrap();
        assert_eq!(card.text, "松风廊北门报到。");
        h.results.send(compared).unwrap();
        h.click(&link).drop_without_applying_deltas();
        let selected = ok(engine.execute(h.commands.try_recv().unwrap()));
        let excerpt = selected.view.as_ref().unwrap().selected_excerpt().unwrap();
        assert_eq!(excerpt.text, "松风廊北门报到。");
        assert_eq!(excerpt.byte_start, (prefix.len() + "请到".len()) as u64);
        assert_eq!(excerpt.byte_end, body.len() as u64);
    }
}

#[test]
fn refining_shared_clues_keeps_the_distinguishing_text_in_each_preview() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    let mut h = Harness::new();
    ok(engine.execute(Command::OpenPlain));
    let morning = "海豚组周日上午的雨天安排。下雨时，上午 10:15 到听竹馆南侧门廊集合。";
    let afternoon = "海豚组周日下午的雨天安排。下雨时，下午 13:25 到北门集合。";
    for (area, body) in [
        ("甲", "海豚组周日上午的晴天安排。天气晴朗时去草坪。"),
        ("乙", afternoon),
        ("丙", morning),
        ("丁", "海豚组周日下午的晴天安排。天气晴朗时去球场。"),
    ] {
        let saved = ok(engine.execute(Command::SaveNote(
            NoteFormat::Text,
            Some(NonEmptyText::new(format!("松湖夏令营周日集合安排（{area}区）")).unwrap()),
            body.into(),
        )));
        h.results.send(saved).unwrap();
        h.frame(false, vec![]).drop_without_applying_deltas();
    }

    let first = ok(engine.execute(search(&mut h, "松湖夏令营 海豚")));
    assert_eq!(first.view.as_ref().unwrap().search_results().len(), 4);
    h.results.send(first).unwrap();
    let rain = ok(engine.execute(search(&mut h, "松湖夏令营 海豚 周日 下雨")));
    assert_eq!(rain.view.as_ref().unwrap().search_results().len(), 2);
    h.results.send(rain).unwrap();
    let frame = h.frame(false, vec![]);
    for text in [morning, afternoon] {
        assert_eq!(highlighted_parts(&frame, text), ["海豚", "周日", "下雨"]);
    }
    assert!(!painted_text(&frame).contains("晴天"));
    frame.drop_without_applying_deltas();

    let last = ok(engine.execute(search(&mut h, "松湖夏令营 海豚 周日 下雨 上午")));
    let hits = last.view.as_ref().unwrap().search_results();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].content().as_str(), morning);
    let link = format!(
        "松湖夏令营周日集合安排（丙区） · v1 · bytes 0..{}",
        morning.len()
    );
    h.results.send(last).unwrap();
    let frame = h.frame(false, vec![]);
    assert_eq!(highlighted_parts(&frame, &link), ["松湖夏令营周日"]);
    assert_eq!(
        highlighted_parts(&frame, morning),
        ["海豚", "周日上午", "下雨", "上午"]
    );
    assert!(!painted_text(&frame).contains("下午"));
    h.no_command();
}

#[test]
fn mixed_clues_select_one_delivery_and_refresh_only_its_current_revision() {
    use radishmemory_application::SourceMatchKind;

    for encrypted in [false, true] {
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
        ok(engine.execute(note(
            "南桥书市周日物料交接单（甲组）",
            "贴着帆船贴纸的箱子送到西苑书店。",
        )));
        ok(engine.execute(note(
            "石湖童书节周日物料交接单（甲组）",
            "贴着蓝鲸贴纸的箱子送到栈桥书屋。",
        )));
        let saved = ok(engine.execute(note(
            "南桥书市周日物料交接单（丙组）",
            "送到拾光馆的是贴着蓝鲸贴纸的箱子。",
        )));
        let old = saved.view.as_ref().unwrap();
        let lineage = old.selected_lineage_id().unwrap().clone();
        let source = old.selected_source_id().unwrap().clone();
        let mut h = Harness::new();
        h.results.send(saved).unwrap();
        for term in ["南桥书市", "蓝鲸贴纸"] {
            let found = ok(engine.execute(search(&mut h, term)));
            assert_eq!(found.view.as_ref().unwrap().search_results().len(), 2);
            h.results.send(found).unwrap();
        }
        let both = ok(engine.execute(search(&mut h, "南桥书市 蓝鲸贴纸")));
        let hits = both.view.as_ref().unwrap().search_results();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].source_id(), &source);
        assert_eq!(hits[0].match_kind(), SourceMatchKind::TitleAndBody);

        // The clue moves in v2. Activating the old link must recompute both
        // the excerpt and highlight offsets, even with the same title.
        let mut writer = fixture.engine();
        ok(writer.execute(open()));
        let body = "贴着蓝鲸贴纸的箱子安排在周日 15:45 到柳荫廊西口交接。";
        let revised = ok(writer.execute(Command::CorrectNote(lineage, source, body.into())));
        let current = revised.view.as_ref().unwrap().selected_source_id().unwrap();
        let refreshed = ok(engine.execute(click_citation(&mut h, both)));
        let view = refreshed.view.as_ref().unwrap();
        assert!(view.selected_excerpt().is_none());
        let hits = view.search_results();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].source_id(), current);
        assert_eq!(hits[0].version().get(), 2);
        assert_eq!(hits[0].match_kind(), SourceMatchKind::TitleAndBody);
        let selected = ok(engine.execute(click_citation(&mut h, refreshed)));
        let excerpt = selected.view.as_ref().unwrap().selected_excerpt().unwrap();
        assert_eq!(excerpt.result.source_id(), current);
        assert_eq!(excerpt.text, &body["贴着".len()..]);
        h.results.send(selected).unwrap();
        let frame = h.frame(false, vec![]);
        assert_eq!(highlighted_parts(&frame, body), ["蓝鲸贴纸"]);
        let visible = painted_text(&frame);
        for other in ["拾光馆", "西苑书店", "栈桥书屋"] {
            assert!(!visible.contains(other));
        }
        frame.drop_without_applying_deltas();
    }
}

#[test]
fn reopened_search_keeps_the_corrected_notice_and_a_separate_current_checklist() {
    use radishmemory_application::SourceMatchKind;

    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        let title = "云帆剧社秋季公演｜灯光清单";
        let checklist = "灯光组需准备遮光板、色片和记号笔。散场后检查借用登记。\n";
        let saved = ok(engine.execute(note(title, checklist))).view.unwrap();
        let previous = "云帆剧社秋季公演，灯光组周五 17:20 到云杉厅北门集合，带蓝色工牌。";
        let draft = ok(engine.execute(note("集合通知", previous))).view.unwrap();
        let current = "云帆剧社秋季公演的灯光组改为周六 16:45 到沐光厅东门集合，仍带蓝色工牌";
        let corrected = ok(engine.execute(Command::CorrectNote(
            draft.selected_lineage_id().unwrap().clone(),
            draft.selected_source_id().unwrap().clone(),
            current.into(),
        )))
        .view
        .unwrap();
        drop(engine);

        let mut engine = fixture.engine();
        let opened = ok(engine.execute(if encrypted {
            Command::OpenEncrypted
        } else {
            Command::OpenPlain
        }));
        let mut h = Harness::new();
        h.results.send(opened).unwrap();
        let found = ok(engine.execute(search(&mut h, "云帆 秋季 公演 灯光组")));
        let [notice, list] = found.view.as_ref().unwrap().search_results() else {
            panic!("expected the two current notes");
        };
        assert_eq!(notice.match_kind(), SourceMatchKind::Body);
        assert_eq!(notice.source_id(), corrected.selected_source_id().unwrap());
        assert_eq!(list.match_kind(), SourceMatchKind::TitleAndBody);
        assert_eq!(list.source_id(), saved.selected_source_id().unwrap());
        h.results.send(found).unwrap();
        let preview = visible_text(&mut h);
        assert!(preview.contains(current) && preview.contains(checklist));
        assert!(!preview.contains("云杉厅北门"));

        // The checklist's v1 is current. Only the notice's v1 was superseded.
        for (label, version, source, body) in [
            (title, 1, &saved, checklist),
            ("集合通知", 2, &corrected, current),
        ] {
            let link = format!("{label} · v{version} · bytes 0..{}", body.len());
            h.click(&link).drop_without_applying_deltas();
            let selected = ok(engine.execute(h.commands.try_recv().unwrap()));
            let excerpt = selected.view.as_ref().unwrap().selected_excerpt().unwrap();
            assert_eq!(
                excerpt.result.source_id(),
                source.selected_source_id().unwrap()
            );
            assert_eq!(excerpt.text, body);
            h.results.send(selected).unwrap();
            h.click("View original").drop_without_applying_deltas();
            let opened = ok(engine.execute(h.commands.try_recv().unwrap()));
            let params = opened.original.as_ref().unwrap().params();
            assert_eq!(&params.source_id, source.selected_source_id().unwrap());
            assert_eq!(params.content.as_str(), body);
            h.results.send(opened).unwrap();
        }
    }
}
