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

fn corrected_note(
    mut run: impl FnMut(Command) -> Snapshot,
    title: &str,
    draft: &str,
    body: &str,
) -> Snapshot {
    let draft = ok(run(note(title, draft))).view.unwrap();
    ok(run(Command::CorrectNote(
        draft.selected_lineage_id().unwrap().clone(),
        draft.selected_source_id().unwrap().clone(),
        body.into(),
    )))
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
            .click("上一段 · Back")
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
        harness
            .click("继续阅读 · Next")
            .drop_without_applying_deltas();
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
        harness
            .click("继续阅读 · Next")
            .drop_without_applying_deltas();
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
        let text = visible_text(&mut harness);
        assert!(text.contains("café second-tail-context"));
        assert!(text.contains("本段无可高亮的搜索词"));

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

        let stale = engine.execute(Command::SelectResult(lineage, source, fragment, None));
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
        h.click(&preview).drop_without_applying_deltas();
        let opened = ok(engine.execute(h.commands.try_recv().unwrap()));
        let excerpt = opened.view.as_ref().unwrap().selected_excerpt().unwrap();
        assert_eq!(excerpt.text, &preview["…".len()..]);
        assert_eq!(excerpt.start, prefix.len() - "前文".len() * 15);
        h.results.send(opened).unwrap();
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

const LONG_TITLE: &str = "风车工坊值班表";
const LATE_TEXT: &str = "西门交接";

fn read_second_excerpt(mut run: impl FnMut(Command) -> Snapshot) -> Harness {
    let mut h = Harness::new();
    let body = format!("{}{}", "前文".repeat(200), LATE_TEXT.repeat(25));
    h.results.send(ok(run(note(LONG_TITLE, &body)))).unwrap();
    let found = ok(run(search(&mut h, "风车工坊")));
    let selected = ok(run(click_citation(&mut h, found)));
    h.results.send(selected).unwrap();
    let text = visible_text(&mut h);
    assert!(text.contains("预览还有下文，点击标题阅读"));
    assert!(text.contains("已打开摘录 · v1"));
    assert!(text.contains("仅标题匹配"));
    assert!(text.contains("从开头编辑") && !text.contains("高亮行"));
    assert!(text.contains("还有下文 · 显示至 80%"));
    assert!(!text.contains(LATE_TEXT));
    h.viewport_size = egui::vec2(760.0, 520.0);
    h.click("继续阅读 · Next").drop_without_applying_deltas();
    h.no_command();
    let text = visible_text(&mut h);
    assert!(text.contains("已到末尾 · 100%"));
    assert!(text.contains(LATE_TEXT));
    assert!(!text.contains("继续阅读 · Next"));
    h
}

#[test]
fn original_keeps_the_visible_excerpt_until_a_different_source_is_selected() {
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        ok(engine.execute(note("另一份短记录", "周一休息")));
        let mut h = read_second_excerpt(|c| engine.execute(c));
        let loads = fixture.provider.key_loads();
        h.click("View original").drop_without_applying_deltas();
        assert_search_cleared(&mut h, LATE_TEXT);
        let opened = ok(engine.execute(h.commands.try_recv().unwrap()));
        assert_eq!(fixture.provider.key_loads() - loads, usize::from(encrypted));
        assert_eq!(opened.original_offset, 1200);
        let params = opened.original.as_ref().unwrap().params();
        assert_eq!(
            &params.content.as_str()[opened.original_offset..],
            LATE_TEXT.repeat(25)
        );
        h.results.send(opened).unwrap();
        let text = visible_text(&mut h);
        assert!(text.contains("v1 · bytes 1200..1500 of 1500"));
        assert!(text.contains(LATE_TEXT));
        h.click("上一段 · Back").drop_without_applying_deltas();
        assert!(visible_text(&mut h).contains("v1 · bytes 0..1200 of 1500"));
        h.click("继续阅读 · Next").drop_without_applying_deltas();
        assert!(visible_text(&mut h).contains(LATE_TEXT));
        h.no_command();

        h.click("另一份短记录").drop_without_applying_deltas();
        h.results
            .send(ok(engine.execute(h.commands.try_recv().unwrap())))
            .unwrap();
        h.click("View original").drop_without_applying_deltas();
        let opened = ok(engine.execute(h.commands.try_recv().unwrap()));
        assert_eq!(opened.original_offset, 0);
        h.results.send(opened).unwrap();
        let text = visible_text(&mut h);
        assert!(text.contains("周一休息"));
        assert!(!text.contains(LATE_TEXT));
        assert!(!text.contains("上一段 · Back"));
        assert!(!text.contains("仅标题匹配"));
    }
}

#[test]
fn corrected_source_withdraws_the_late_excerpt_before_opening_the_original() {
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        let mut h = read_second_excerpt(|c| engine.execute(c));
        let view = h.app.controller.as_ref().unwrap();
        let mut writer = fixture.engine();
        ok(writer.execute(if encrypted {
            Command::OpenEncrypted
        } else {
            Command::OpenPlain
        }));
        ok(writer.execute(Command::CorrectNote(
            view.selected_lineage_id().unwrap().clone(),
            view.selected_source_id().unwrap().clone(),
            "改到南门".into(),
        )));
        h.click("View original").drop_without_applying_deltas();
        let refreshed = ok(engine.execute(h.commands.try_recv().unwrap()));
        assert!(refreshed.original.is_none());
        assert_eq!(refreshed.original_offset, 0);
        let view = refreshed.view.as_ref().unwrap();
        assert!(view.selected_excerpt().is_none());
        assert_eq!(view.search_results()[0].version().get(), 2);
        h.results.send(refreshed).unwrap();
        h.viewport_size = egui::vec2(1080.0, 720.0);
        let text = visible_text(&mut h);
        assert!(text.contains("Source changed"));
        assert!(text.contains("改到南门"));
        assert!(!text.contains(LATE_TEXT));
    }
}

#[test]
fn denied_original_read_does_not_reuse_the_excerpt_or_retry() {
    use radishmemory_source_vault::SourceVaultErrorCode;

    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ready(&mut engine);
    let mut h = read_second_excerpt(|c| engine.execute(c));
    let loads = fixture.provider.key_loads();
    fixture
        .provider
        .fail_on_key_load_with(loads + 1, SourceVaultErrorCode::KeyStoreDenied);
    h.click("View original").drop_without_applying_deltas();
    let failed = engine.execute(h.commands.try_recv().unwrap());
    assert!(failed.view.is_none() && failed.original.is_none());
    assert_eq!(failed.original_offset, 0);
    h.results.send(failed).unwrap();
    let text = visible_text(&mut h);
    assert!(text.contains("KeyStoreDenied"));
    assert!(!text.contains(LONG_TITLE) && !text.contains(LATE_TEXT));
    assert_eq!(fixture.provider.key_loads(), loads + 1);
    h.no_command();
}

#[test]
fn opened_excerpt_and_original_highlight_only_the_submitted_terms_on_each_page() {
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        let mut h = Harness::new();
        let course = "棠溪手作节周日拓印课";
        let opening = format!("{course}使用纹样滚筒。");
        let first = format!("{opening}{}", "布".repeat(400 - opening.chars().count()));
        let last = "纹样滚筒交至青瓦院。";
        let saved = ok(engine.execute(note(course, &format!("{first}{last}"))));
        h.results.send(saved).unwrap();
        let found = ok(engine.execute(search(&mut h, "棠溪手作节周日拓印课 纹样滚筒")));
        let selected = ok(engine.execute(click_citation(&mut h, found)));
        h.results.send(selected).unwrap();
        h.app.search_query = "青瓦院".into();
        h.viewport_size = egui::vec2(760.0, 520.0);

        // The result preview ends in an ellipsis. Match the unmodified reader text.
        let frame = h.frame(false, vec![]);
        assert!(painted_text(&frame).contains("已打开摘录 · v1"));
        assert!(painted_text(&frame).contains("本段搜索词已高亮"));
        assert_eq!(highlighted_parts(&frame, &first), [course, "纹样滚筒"]);
        frame.drop_without_applying_deltas();
        h.click("继续阅读 · Next").drop_without_applying_deltas();
        let frame = h.frame(false, vec![]);
        assert_eq!(highlighted_parts(&frame, last), ["纹样滚筒"]);
        frame.drop_without_applying_deltas();
        h.no_command();

        h.click("View original").drop_without_applying_deltas();
        h.results
            .send(ok(engine.execute(h.commands.try_recv().unwrap())))
            .unwrap();
        let frame = h.frame(false, vec![]);
        assert!(painted_text(&frame).contains("已打开原文 · v1"));
        assert_eq!(highlighted_parts(&frame, last), ["纹样滚筒"]);
        frame.drop_without_applying_deltas();
        h.click("上一段 · Back").drop_without_applying_deltas();
        let frame = h.frame(false, vec![]);
        assert_eq!(highlighted_parts(&frame, &first), [course, "纹样滚筒"]);
        frame.drop_without_applying_deltas();
        h.no_command();
    }
}

#[test]
fn disconnected_worker_cannot_leave_a_highlighted_excerpt_on_screen() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ready(&mut engine);
    let mut h = read_second_excerpt(|c| engine.execute(c));
    let loads = fixture.provider.key_loads();
    drop(std::mem::replace(
        &mut h.commands,
        std::sync::mpsc::channel().1,
    ));
    h.click("View original").drop_without_applying_deltas();
    let text = visible_text(&mut h);
    assert!(!text.contains("已打开摘录") && !text.contains(LATE_TEXT));
    assert!(h.app.controller.is_none() && h.app.state.original.is_none());
    assert_eq!(fixture.provider.key_loads(), loads);
}

#[test]
fn equally_long_previews_show_whose_instructions_precede_a_late_station_hit() {
    let first = "望川观星夜的南岭站和北岭站都配发银月星图夹。";
    let south = "望川观星夜，南岭站的银月星图夹最晚 21:35 送到听松廊东侧的回收台，随件附盖有蓝色弯月章的交接联。请勿交给北岭站。";
    let north = "望川观星夜，北岭站的银月星图夹最晚 21:05 送到落霞厅西侧的服务台，随件附盖有金色星辰章的领取联。请勿交给南岭站。";
    assert_eq!(south.len(), north.len());
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        let mut h = Harness::new();
        for (station, last) in [("南岭站", south), ("北岭站", north)] {
            let title = format!("望川观星夜｜{station}器材交接记录");
            let body = format!("{first}\n{}\n{last}\n", "观察".repeat(220));
            h.results
                .send(ok(engine.execute(note(&title, &body))))
                .unwrap();
            h.frame(false, vec![]).drop_without_applying_deltas();
        }
        for (query, a, b) in [
            ("南岭站", vec!["南岭站"], vec!["南岭站"]),
            (
                "南岭站 银月星图夹",
                vec!["南岭站", "银月星图夹"],
                vec!["银月星图夹", "南岭站"],
            ),
        ] {
            let found = ok(engine.execute(search(&mut h, query)));
            assert_eq!(found.view.as_ref().unwrap().search_results().len(), 2);
            h.results.send(found).unwrap();
            let frame = h.frame(false, vec![]);
            assert_eq!(highlighted_parts(&frame, &format!("{south}…")), a);
            assert_eq!(highlighted_parts(&frame, &format!("{north}…")), b);
            let text = painted_text(&frame);
            assert_eq!(text.matches("仅显示命中片段").count(), 2);
            assert!(!text.contains("观察观察"));
            frame.drop_without_applying_deltas();
        }
    }
}

#[test]
fn second_result_keeps_the_unmatched_line_when_paging_then_opening_the_original() {
    let title = "清漪版画节｜芦湾站器材交接记录";
    let other = "清漪版画节｜浮桥站器材交接记录";
    let line = "芦湾站的海棠印章盒交到玉兰廊。请勿交给浮桥站。";
    let condition = "若现场无人，存入 37 号柜，钥匙投入白鹭信箱。";
    let end = format!("{line}\n{condition}\n");
    let header = "芦湾站和浮桥站各领一套海棠印章盒。";
    let body = |lead: &str, tail: &str| {
        let first = format!("{header}{lead}\n");
        format!(
            "{first}{}\n{tail}",
            "纸".repeat(399 - first.chars().count())
        )
    };
    let target = body("本站物品按小组编号分别保管。", &end);
    let distractor = body(
        "与芦湾站的海棠印章盒分开保管。",
        "浮桥站的海棠印章盒交到紫藤架。请勿交给芦湾站。\n若现场无人，存入 62 号柜，钥匙投入翠鸟信箱。\n",
    );
    assert_eq!(target.len(), distractor.len());
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        let mut h = Harness::new();
        for (name, content) in [(title, &target), (other, &distractor)] {
            let saved = corrected_note(
                |c| engine.execute(c),
                name,
                "按旧安排使用 16 号柜。",
                content,
            );
            h.results.send(saved).unwrap();
            h.frame(false, vec![]).drop_without_applying_deltas();
        }
        let found = ok(engine.execute(search(&mut h, "芦湾站 海棠印章盒")));
        let hits = found.view.as_ref().unwrap().search_results();
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[1].title().unwrap().as_str(), title);
        let id = hits[1].source_id().clone();
        h.results.send(found).unwrap();
        let preview = visible_text(&mut h);
        assert!(preview.contains(line) && !preview.contains("若现场无人"));
        let label = format!("{title} · v2 · bytes 0..{}", target.len());
        h.click(&label).drop_without_applying_deltas();
        let selected = ok(engine.execute(h.commands.try_recv().unwrap()));
        let first = selected.view.as_ref().unwrap().selected_excerpt().unwrap();
        assert_eq!(first.result.source_id(), &id);
        assert!(!first.text.contains(condition));
        h.results.send(selected).unwrap();
        h.click("继续阅读 · Next").drop_without_applying_deltas();
        let frame = h.frame(false, vec![]);
        assert_eq!(highlighted_parts(&frame, &end), ["芦湾站", "海棠印章盒"]);
        let text = painted_text(&frame);
        assert!(text.contains("已打开摘录 · v2"));
        assert!(!text.contains("翠鸟信箱") && !text.contains("16 号柜"));
        frame.drop_without_applying_deltas();
        h.click("View original").drop_without_applying_deltas();
        let original = ok(engine.execute(h.commands.try_recv().unwrap()));
        let source = original.original.as_ref().unwrap().params();
        assert_eq!(source.source_id, id);
        assert_eq!(&source.content.as_str()[original.original_offset..], end);
    }
}

#[test]
fn long_wrapped_preview_reveals_the_highlight_without_moving_the_line_start() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    let mut h = Harness::new();
    h.viewport_size = egui::vec2(980.0, 940.0);
    ok(engine.execute(Command::OpenPlain));
    let lead = "前文".repeat(165);
    let line = format!("{lead}集合地点在东门。");
    let body = format!("{line}\n带上工牌。");
    h.results
        .send(ok(engine.execute(note("值班", &body))))
        .unwrap();
    let found = ok(engine.execute(search(&mut h, "集合")));
    h.results.send(found).unwrap();
    h.click(&line).drop_without_applying_deltas();
    for label in ["已打开摘录", "已打开原文"] {
        let opened = ok(engine.execute(h.commands.try_recv().unwrap()));
        assert_eq!(
            opened
                .view
                .as_ref()
                .unwrap()
                .selected_excerpt()
                .unwrap()
                .start,
            0
        );
        h.results.send(opened).unwrap();
        for _ in 0..2 {
            let frame = h.frame(false, vec![]);
            let text = painted_text(&frame);
            assert!(text.contains(label) && text.contains("已定位到命中行"));
            let (clip, pos) = frame
                .shapes
                .iter()
                .find_map(|shape| {
                    let egui::epaint::Shape::Text(t) = &shape.shape else {
                        return None;
                    };
                    if t.galley.text() != body {
                        return None;
                    }
                    let cursor = egui::text::CCursor::new(lead.chars().count());
                    Some((
                        shape.clip_rect,
                        t.pos + t.galley.pos_from_cursor(cursor).center().to_vec2(),
                    ))
                })
                .unwrap();
            assert!(clip.contains(pos), "highlight {pos:?} outside {clip:?}");
            frame.drop_without_applying_deltas();
        }
        if label == "已打开摘录" {
            h.click("View original").drop_without_applying_deltas();
        }
    }
    h.no_command();
}

#[test]
fn clicking_the_second_results_late_line_skips_intervening_pages_in_both_body_modes() {
    let first = "芦湾站与浮桥站各领一套海棠印章盒。";
    let line = "清漪版画节，芦湾站的海棠印章盒交到玉兰廊。";
    let end = format!("{line}\r\n如无人值守，请用 37 号柜。");
    let prefix = format!("{first}\r\n{}\r\n", "纸🌉".repeat(700));
    let target = format!("{prefix}{end}");
    let other = format!(
        "{prefix}浮桥站的海棠印章盒交到紫藤架，请与芦湾站的海棠印章盒分开。\r\n如无人值守，请用 62 号柜。"
    );
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        let saved = corrected_note(|c| engine.execute(c), "芦湾站", "旧安排", &target);
        let id = saved.view.unwrap().selected_source_id().unwrap().clone();
        let mut h = Harness::new();
        h.results
            .send(ok(engine.execute(note("浮桥站", &other))))
            .unwrap();
        let found = ok(engine.execute(search(&mut h, "芦湾站 海棠印章盒")));
        let hits = found.view.as_ref().unwrap().search_results();
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[1].source_id(), &id);
        h.results.send(found).unwrap();
        let text = visible_text(&mut h);
        assert!(text.contains("点击高亮行定位正文") && !text.contains("37 号柜"));
        h.app.search_query = "未提交的草稿".into();
        h.click(&format!("{line}…")).drop_without_applying_deltas();
        assert_search_cleared(&mut h, line);
        let selected = ok(engine.execute(h.commands.try_recv().unwrap()));
        let hit = selected.view.as_ref().unwrap().selected_excerpt().unwrap();
        assert_eq!(hit.result.source_id(), &id);
        assert_eq!(hit.start, prefix.len());
        assert_eq!(hit.text, end);
        assert!(hit.previous.is_some() && hit.next.is_none());
        h.results.send(selected).unwrap();
        let frame = h.frame(false, vec![]);
        assert_eq!(highlighted_parts(&frame, &end), ["芦湾站", "海棠印章盒"]);
        assert!(!painted_text(&frame).contains("62 号柜"));
        frame.drop_without_applying_deltas();
        h.click("View original").drop_without_applying_deltas();
        let original = ok(engine.execute(h.commands.try_recv().unwrap()));
        assert_eq!(original.original_offset, prefix.len());
        assert_eq!(original.original.as_ref().unwrap().params().source_id, id);
        h.results.send(original).unwrap();
        let text = visible_text(&mut h);
        assert!(text.contains("已打开原文 · v2") && text.contains("37 号柜"));
        // The same terms occur at the beginning of both notes. Edit the selected occurrence.
        h.click("Edit note…").drop_without_applying_deltas();
        let edit = ok(engine.execute(h.commands.try_recv().unwrap()));
        assert_eq!(edit.original.unwrap().params().source_id, id);
        assert_eq!(
            edit.edit_position.as_ref().map(|p| p.cursor_char),
            Some(prefix.chars().count() + "清漪版画节，".chars().count())
        );
        h.no_command();
    }
}

#[test]
fn similar_current_notes_keep_their_own_highlights_and_originals_when_switching() {
    let event = "澄江风筝节周日试飞";
    let common = format!("{event}，青石营地和柳岸营地都使用云纹线盘。");
    let other_title = "澄江风筝节｜周日试飞 · 柳岸营地交接记录";
    let title = "澄江风筝节｜周日试飞 · 青石营地交接记录";
    let other_text = format!("{common}柳岸营地的云纹线盘交到望江廊。");
    let other = format!("通知：{other_text}");
    let first = format!("{common}\n{}\n", "风".repeat(398 - common.chars().count()));
    let last = "青石营地的云纹线盘送到芦苇亭。";
    let target = format!("{first}{last}");

    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        let mut h = Harness::new();
        for (name, body) in [(title, &target), (other_title, &other)] {
            let current = corrected_note(
                |c| engine.execute(c),
                name,
                &format!("{common}旧交接处。"),
                body,
            );
            h.results.send(current).unwrap();
            h.frame(false, vec![]).drop_without_applying_deltas();
        }
        let found = ok(engine.execute(search(&mut h, "澄江风筝节周日试飞 青石营地 云纹线盘")));
        let view = found.view.as_ref().unwrap();
        let [a, b] = view.search_results() else {
            panic!("expected both current notes")
        };
        assert_ne!(a.source_id(), b.source_id());
        assert!(
            view.search_results()
                .iter()
                .all(|hit| hit.version().get() == 2)
        );
        h.results.send(found).unwrap();

        let preview = h.frame(false, vec![]);
        assert_eq!(
            highlighted_parts(&preview, &common),
            [event, "青石营地", "云纹线盘"]
        );
        assert_eq!(highlighted_parts(&preview, last), ["青石营地", "云纹线盘"]);
        let text = painted_text(&preview);
        assert!(text.contains("…") && !text.contains("风风风"));
        preview.drop_without_applying_deltas();

        for (name, body, tail, marks) in [
            (title, &target, last, vec!["青石营地", "云纹线盘"]),
            (
                other_title,
                &other,
                other_text.as_str(),
                vec![event, "青石营地", "云纹线盘", "云纹线盘"],
            ),
        ] {
            let label = format!("{name} · v2 · bytes 0..{}", body.len());
            h.click(&label).drop_without_applying_deltas();
            let selected = ok(engine.execute(h.commands.try_recv().unwrap()));
            let hit = selected.view.as_ref().unwrap().selected_excerpt().unwrap();
            assert_eq!(hit.result.title().unwrap().as_str(), name);
            let id = hit.result.source_id().clone();
            h.results.send(selected).unwrap();
            if name == title {
                h.click("继续阅读 · Next").drop_without_applying_deltas();
            }
            let frame = h.frame(false, vec![]);
            assert!(painted_text(&frame).contains("已打开摘录 · v2"));
            assert!(painted_text(&frame).contains("本段搜索词已高亮"));
            assert_eq!(highlighted_parts(&frame, tail), marks);
            frame.drop_without_applying_deltas();
            h.click("View original").drop_without_applying_deltas();
            let opened = ok(engine.execute(h.commands.try_recv().unwrap()));
            let original = opened.original.as_ref().unwrap().params();
            assert_eq!(original.source_id, id);
            assert_eq!(&original.content.as_str()[opened.original_offset..], tail);
            h.results.send(opened).unwrap();
            let frame = h.frame(false, vec![]);
            let text = painted_text(&frame);
            assert!(text.contains("已打开原文 · v2"));
            assert!(!text.contains("旧交接处"));
            assert_eq!(highlighted_parts(&frame, tail), marks);
            frame.drop_without_applying_deltas();
        }
    }
}
