use super::{
    test_support::{Harness, painted_text, visible_label},
    *,
};
use crate::worker::tests::{Fixture, ok, ready};
use radishmemory_application::{DeletionOverallStatus, FileExportRequest, SourceMatchKind};
use std::fs;

fn painted(harness: &mut Harness) -> String {
    let frame = harness.frame(false, vec![]);
    let text = painted_text(&frame);
    frame.drop_without_applying_deltas();
    text
}

fn paste(harness: &mut Harness, text: &str) {
    harness
        .frame(false, vec![egui::Event::Paste(text.into())])
        .drop_without_applying_deltas();
}

#[test]
fn notes_can_be_written_found_corrected_and_read_from_history_in_both_body_modes() {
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

        let previous = "# Synthetic project\r\n\r\n蓝色主题 cobalt";
        let corrected = "红色主题 crimson";
        harness.click("New note…").drop_without_applying_deltas();
        harness.click("Save note").drop_without_applying_deltas();
        harness.no_command();
        harness.click("Markdown").drop_without_applying_deltas();
        harness
            .click("Optional title")
            .drop_without_applying_deltas();
        paste(&mut harness, "Synthetic project");
        harness
            .click("Enter or paste the source text")
            .drop_without_applying_deltas();
        paste(&mut harness, previous);
        harness.click("Save note").drop_without_applying_deltas();
        let command = harness.commands.try_recv().unwrap();
        assert!(
            matches!(&command, Command::SaveNote(NoteFormat::Markdown, Some(title), body)
            if title.as_str() == "Synthetic project" && body == previous)
        );
        let saved = ok(engine.execute(command));
        let version = saved.view.as_ref().unwrap().selected_version().unwrap();
        let lineage = version.lineage_id().clone();
        let base = version.source_id().clone();
        assert_eq!(version.version().get(), 1);
        assert_eq!(version.media_type().as_str(), "text/markdown");
        assert!(is_note_producer(version.producer()));
        harness.results.send(saved).unwrap();

        harness.app.search_query = "蓝色主题".into();
        harness.click("Search").drop_without_applying_deltas();
        let found = ok(engine.execute(harness.commands.try_recv().unwrap()));
        let result = &found.view.as_ref().unwrap().search_results()[0];
        assert_eq!(result.source_id(), &base);
        assert_eq!(result.content().as_str(), previous);
        let link = format!(
            "Synthetic project · v1 · bytes {}..{}",
            result.byte_start(),
            result.byte_end(),
        );
        harness.results.send(found).unwrap();
        harness.click(&link).drop_without_applying_deltas();
        let selected = ok(engine.execute(harness.commands.try_recv().unwrap()));
        assert_eq!(
            selected.view.as_ref().unwrap().selected_source_id(),
            Some(&base)
        );
        harness.results.send(selected).unwrap();

        harness
            .click("View original")
            .drop_without_applying_deltas();
        let read = ok(engine.execute(harness.commands.try_recv().unwrap()));
        let original = read.original.as_ref().unwrap().params();
        let binding = original.origin_ref.clone();
        assert_eq!(original.content.as_str(), previous);
        assert!(
            binding
                .as_ref()
                .unwrap()
                .as_str()
                .starts_with("origin-binding-")
        );
        harness.results.send(read).unwrap();
        assert!(painted(&mut harness).contains("# Synthetic project"));
        harness.click("Edit note…").drop_without_applying_deltas();
        harness
            .results
            .send(ok(engine.execute(harness.commands.try_recv().unwrap())))
            .unwrap();
        assert!(painted(&mut harness).contains("The previous text stays available"));
        match harness.app.note_draft.as_mut().unwrap() {
            NoteDraft::Correction { body, .. } => {
                assert_eq!(body, previous);
                *body = corrected.into();
            }
            NoteDraft::New { .. } => panic!("expected a correction draft"),
        }
        harness
            .click("Save correction")
            .drop_without_applying_deltas();
        assert!(!painted(&mut harness).contains("cobalt"));
        let command = harness.commands.try_recv().unwrap();
        assert!(matches!(&command, Command::CorrectNote(id, version, body)
            if id == &lineage && version == &base && body == corrected));
        let saved = ok(engine.execute(command));
        let current = saved.view.as_ref().unwrap().selected_version().unwrap();
        assert_eq!(current.lineage_id(), &lineage);
        assert_eq!(current.title().unwrap().as_str(), "Synthetic project");
        assert_eq!(current.version().get(), 2);
        assert_eq!(current.media_type().as_str(), "text/markdown");
        let new_id = current.source_id().clone();
        assert_eq!(saved.view.as_ref().unwrap().versions().len(), 2);
        harness.results.send(saved).unwrap();

        let old_query = ok(engine.execute(Command::Search("蓝色主题".into())));
        assert!(old_query.view.as_ref().unwrap().search_results().is_empty());
        let new_query = ok(engine.execute(Command::Search("红色主题".into())));
        let result = &new_query.view.as_ref().unwrap().search_results()[0];
        assert_eq!(result.source_id(), &new_id);
        assert_eq!(result.content().as_str(), corrected);
        let new_original = ok(engine.execute(Command::ReadOriginal { edit: false }));
        let source = new_original.original.as_ref().unwrap().params();
        assert_eq!(source.origin_ref, binding);
        assert_eq!(source.supersedes_source_ids, vec![base.clone()]);
        harness.results.send(new_original).unwrap();
        harness.click("v1").drop_without_applying_deltas();
        let historical = ok(engine.execute(harness.commands.try_recv().unwrap()));
        assert_eq!(
            historical.view.as_ref().unwrap().selected_source_id(),
            Some(&base)
        );
        harness.results.send(historical).unwrap();
        assert!(!painted(&mut harness).contains("Original text"));
        harness.click("Edit note…").drop_without_applying_deltas();
        harness.no_command();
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
            previous
        );
        harness.results.send(original).unwrap();
        assert!(painted(&mut harness).contains("蓝色主题 cobalt"));

        let exports = fixture.root.join("export");
        let export = exports.join("synthetic-v1.md");
        ok(engine.execute(Command::Export(
            FileExportRequest::new(export.clone(), vec![exports]).unwrap(),
        )));
        assert_eq!(fs::read(export).unwrap(), previous.as_bytes());
        assert_eq!(fs::read_dir(fixture.root.join("input")).unwrap().count(), 0);

        drop(engine);
        let mut engine = fixture.engine();
        let reopened = ok(engine.execute(if encrypted {
            Command::OpenEncrypted
        } else {
            Command::OpenPlain
        }));
        assert_eq!(reopened.view.unwrap().selected_source_id(), Some(&new_id));
        ok(engine.execute(Command::SelectVersion(base.clone())));
        let historical = ok(engine.execute(Command::ReadOriginal { edit: false }));
        let prior = historical.original.as_ref().unwrap().params();
        assert_eq!(prior.source_id, base);
        assert_eq!(prior.content.as_str(), previous);

        // A fresh window may be displaying history when the user searches again.
        // The shared title must never bring back the superseded body.
        let mut reopened_ui = Harness::new();
        reopened_ui.results.send(historical).unwrap();
        assert!(painted(&mut reopened_ui).contains("蓝色主题 cobalt"));
        reopened_ui.app.search_query = "project cobalt".into();
        reopened_ui.click("Search").drop_without_applying_deltas();
        let old = ok(engine.execute(reopened_ui.commands.try_recv().unwrap()));
        assert!(old.view.as_ref().unwrap().search_results().is_empty());
        reopened_ui.results.send(old).unwrap();
        assert!(!painted(&mut reopened_ui).contains("蓝色主题 cobalt"));

        reopened_ui.app.search_query = "project crimson".into();
        reopened_ui.click("Search").drop_without_applying_deltas();
        let current = ok(engine.execute(reopened_ui.commands.try_recv().unwrap()));
        let [hit] = current.view.as_ref().unwrap().search_results() else {
            panic!("expected only the corrected note");
        };
        assert_eq!(hit.match_kind(), SourceMatchKind::TitleAndBody);
        assert_eq!(hit.source_id(), &new_id);
        let link = format!("Synthetic project · v2 · bytes 0..{}", corrected.len());
        reopened_ui.results.send(current).unwrap();
        reopened_ui.click(&link).drop_without_applying_deltas();
        let selected = ok(engine.execute(reopened_ui.commands.try_recv().unwrap()));
        assert_eq!(
            selected.view.as_ref().unwrap().selected_source_id(),
            Some(&new_id)
        );
        reopened_ui.results.send(selected).unwrap();
        reopened_ui
            .click("View original")
            .drop_without_applying_deltas();
        let original = ok(engine.execute(reopened_ui.commands.try_recv().unwrap()));
        let params = original.original.as_ref().unwrap().params();
        assert_eq!(params.source_id, new_id);
        assert_eq!(params.content.as_str(), corrected);
        reopened_ui.results.send(original).unwrap();
        let text = painted(&mut reopened_ui);
        assert!(text.contains("Original text") && text.contains(corrected));
        assert!(!text.contains("蓝色主题 cobalt"));

        // Preserve the historical selection for the lineage deletion check.
        ok(engine.execute(Command::SelectVersion(base)));
        let deleted = ok(engine.execute(Command::Delete));
        assert_eq!(
            deleted.last_deletion.unwrap().params().overall_status,
            DeletionOverallStatus::Completed
        );
        assert!(deleted.view.unwrap().sources().is_empty());
        assert!(
            ok(engine.execute(Command::Search("红色主题".into())))
                .view
                .unwrap()
                .search_results()
                .is_empty()
        );
    }
}

const TARGET: &str = "东岸交接时出示紫藤票。";

fn long_note() -> String {
    format!(
        "清单🌉\r\n{}\n{TARGET}\r\n离开前锁门。\n",
        "西岸交接时出示白芷票。\r下一站备忘。\r\n".repeat(50)
    )
}

#[test]
fn partial_search_opens_the_best_sentence_and_highlights_only_original_bytes() {
    let query = "临溪木作展临时调整安排，**银杏组的拼花板领取地点**";
    let prefix = format!(
        "临溪木作展，银杏组和蓝桉组各领一块拼花板。\r\n{}\r\n",
        "布展🌱".repeat(250)
    );
    let line = "临溪木作展，银杏组的拼花板领取地点为白茶厅东门。";
    let target = format!("{prefix}{line}");
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        for (title, body) in [
            ("南园", target.clone()),
            (
                "北园",
                format!("{prefix}临溪木作展，蓝桉组的拼花板领取地点为石榴厅西门。"),
            ),
        ] {
            ok(engine.execute(Command::SaveNote(
                NoteFormat::Text,
                Some(NonEmptyText::new(format!("临溪木作展｜{title}布展单")).unwrap()),
                body,
            )));
        }
        let question = ok(engine.execute(Command::PreviewQuestion(
            QuestionInput {
                question: query.into(),
                keywords: String::new(),
            },
            SourceSearchFilters::default(),
        )));
        assert!(
            question
                .view
                .unwrap()
                .question()
                .unwrap()
                .evidence
                .is_empty()
        );
        let mut h = Harness::new();
        let found = ok(engine.execute(Command::Search(query.into())));
        let hits = found.view.as_ref().unwrap().search_results();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].content().as_str(), target);
        h.results.send(found).unwrap();
        assert!(painted(&mut h).contains("正文部分匹配 · 预览中没有「临时调整安排」"));
        h.app.search_query = "尚未提交".into();
        h.click(&format!("…{line}")).drop_without_applying_deltas();
        let selected = ok(engine.execute(h.commands.try_recv().unwrap()));
        let excerpt = selected.view.as_ref().unwrap().selected_excerpt().unwrap();
        assert_eq!(excerpt.start, prefix.len());
        let words = ["临溪木作展", "银杏组的拼花板领取地点"];
        assert_eq!(
            excerpt
                .matches(excerpt.text)
                .into_iter()
                .map(|r| &excerpt.text[r])
                .collect::<Vec<_>>(),
            words
        );
        h.results.send(selected).unwrap();
        h.click("Edit note…").drop_without_applying_deltas();
        h.results
            .send(ok(engine.execute(h.commands.try_recv().unwrap())))
            .unwrap();
        assert_editor_highlights(
            h.frame(false, vec![]),
            &target,
            &words.map(|word| (word, target.rfind(word).unwrap())),
        );
        assert_visible(&mut h, &target, "白茶厅东门");
    }
}

fn select_line(h: &mut Harness, mut run: impl FnMut(Command) -> Snapshot, query: &str, line: &str) {
    h.app.search_query = query.into();
    h.click("Search").drop_without_applying_deltas();
    h.results
        .send(ok(run(h.commands.try_recv().unwrap())))
        .unwrap();
    h.app.search_query = "尚未提交".into();
    h.click(line).drop_without_applying_deltas();
    h.results
        .send(ok(run(h.commands.try_recv().unwrap())))
        .unwrap();
    assert!(painted(h).contains("已定位到命中行"));
}

// The whole galley is present even when most of its rows are clipped.
fn editor_position_in_frame(
    frame: &egui::FullOutput,
    body: &str,
    word: &str,
) -> (egui::Rect, egui::Pos2) {
    assert!(painted_text(frame).contains("Save correction"));
    let mut cursor = egui::text::CCursor::new(body[..body.rfind(word).unwrap()].chars().count());
    cursor.prefer_next_row = true;
    let result = frame.shapes.iter().rev().find_map(|shape| {
        let egui::epaint::Shape::Text(t) = &shape.shape else {
            return None;
        };
        (t.galley.text() == body).then(|| {
            (
                shape.clip_rect,
                t.pos + t.galley.pos_from_cursor(cursor).center().to_vec2(),
            )
        })
    });
    result.expect("editor must render the entire source")
}

fn editor_position(h: &mut Harness, body: &str, word: &str) -> (egui::Rect, egui::Pos2) {
    editor_position_in_frame(&h.frame(false, vec![]), body, word)
}

fn assert_visible(h: &mut Harness, body: &str, word: &str) {
    let (clip, position) = editor_position(h, body, word);
    assert!(
        clip.contains(position),
        "editor target {position:?} outside {clip:?}"
    );
}

const NOTE_GUIDE: &str = "点击高亮行定位正文，笔记可从该行编辑";
const EDIT_START: &str = "从开头编辑 · 可先点高亮行";
const EDIT_LINE: &str = "从所选行编辑";

// Inspect the editable galley, including clipped rows and duplicate terms, not the
// search result or reader that can still be painted behind the modal.
fn assert_editor_highlights(frame: egui::FullOutput, body: &str, expected: &[(&str, usize)]) {
    let job = frame
        .shapes
        .iter()
        .rev()
        .find_map(|shape| match &shape.shape {
            egui::epaint::Shape::Text(text)
                if text.galley.job.keep_trailing_whitespace && text.galley.text() == body =>
            {
                Some(&text.galley.job)
            }
            _ => None,
        })
        .expect("missing editor body");
    let actual: Vec<_> = job
        .sections
        .iter()
        .filter(|section| section.format.background != egui::Color32::TRANSPARENT)
        .map(|section| {
            assert_eq!(
                section.format.background,
                egui::Color32::from_rgb(255, 220, 105)
            );
            let start = section.byte_range.start.0;
            (&job.text[start..section.byte_range.end.0], start)
        })
        .collect();
    assert_eq!(actual, expected);
    frame.drop_without_applying_deltas();
}

fn select_editor_chars(h: &Harness, range: std::ops::Range<usize>) {
    let id = egui::Id::new(NOTE_BODY_ID);
    let mut state = egui::TextEdit::load_state(&h.context, id).unwrap();
    state
        .cursor
        .set_char_range(Some(egui::text::CCursorRange::two(
            egui::text::CCursor::new(range.start),
            egui::text::CCursor::new(range.end),
        )));
    state.store(&h.context, id);
}

#[test]
fn keyboard_can_edit_from_either_title_when_the_body_has_no_matching_line() {
    use egui::{Key, Modifiers, accesskit::Role};
    use test_support::{activate_result_from_keyboard, assert_focus, enter, press, tab_to};

    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        let title = "河湾读书会 · 器材交接";
        let body = format!(
            "借用折椅请登记。\r\n{}\n归还折椅请到西门。",
            "手工纸🌉".repeat(300)
        );
        ok(engine.execute(Command::SaveNote(
            NoteFormat::Text,
            Some(NonEmptyText::new(title).unwrap()),
            body.clone(),
        )));
        for catalog in [false, true] {
            let mut h = Harness::new();
            h.viewport_size = egui::vec2(760.0, 520.0);
            h.context.enable_accesskit();
            h.app.search_query = "河湾读书会 笔记".into();
            let found = ok(engine.execute(Command::Search(h.app.search_query.as_str().into())));
            let hit = &found.view.as_ref().unwrap().search_results()[0];
            assert_eq!(hit.match_kind(), SourceMatchKind::PartialTitle);
            h.results.send(found).unwrap();
            let select = if catalog {
                tab_to(&mut h, Role::Button, title);
                let command = enter(&mut h);
                assert!(matches!(command, Command::SelectLineage(_)));
                command
            } else {
                let link = format!("{title} · v1 · bytes 0..{}", body.len());
                activate_result_from_keyboard(&mut h, &link)
            };
            h.results.send(ok(engine.execute(select))).unwrap();
            if !catalog {
                assert_focus(&mut h, Role::Button, "View original");
                let frame = h.frame(false, vec![]);
                visible_label(&frame, "按 Shift+Tab 再按 Enter 编辑笔记");
                assert!(painted_text(&frame).contains("从开头编辑"));
                h.frame(false, press(Key::Tab, Modifiers::SHIFT))
                    .drop_without_applying_deltas();
            }
            assert_focus(&mut h, Role::Button, "Edit note…");
            visible_label(&h.frame(false, vec![]), "按 Enter 编辑笔记");
            let edit = enter(&mut h);
            assert!(matches!(edit, Command::ReadOriginal { edit: true }));
            h.results.send(ok(engine.execute(edit))).unwrap();
            let first = h.frame(false, vec![]);
            let (clip, start) = editor_position_in_frame(&first, &body, "借用折椅");
            assert!(clip.contains(start));
            assert!(
                h.context
                    .memory(|m| m.has_focus(egui::Id::new(NOTE_BODY_ID)))
            );
            h.frame(false, vec![egui::Event::Text("甲".into())])
                .drop_without_applying_deltas();
            let Some(NoteDraft::Correction {
                body: draft,
                highlights,
                ..
            }) = &h.app.note_draft
            else {
                panic!("expected a correction draft");
            };
            assert_eq!(draft, &format!("甲{body}"));
            assert!(highlights.is_empty());
            h.no_command();
        }
    }
}

#[test]
fn keyboard_edits_the_late_hit_then_discards_and_rechecks_the_source() {
    for encrypted in [false, true] {
        for size in [egui::vec2(1080.0, 720.0), egui::vec2(760.0, 520.0)] {
            check_keyboard_edit(encrypted, size);
        }
    }
}

fn check_keyboard_edit(encrypted: bool, size: egui::Vec2) {
    use egui::{Key, Modifiers, accesskit::Role};
    use test_support::{activate_result_from_keyboard, assert_focus, enter, press};

    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    if encrypted {
        ready(&mut engine);
    } else {
        ok(engine.execute(Command::OpenPlain));
    }
    let line = "归还灯箱请到南门。";
    let body = format!("领用灯箱请登记。\r\n{}\n{line}", "手工纸🌉".repeat(300));
    let saved = ok(engine.execute(Command::SaveNote(
        NoteFormat::Text,
        Some(NonEmptyText::new("灯会备忘").unwrap()),
        body.clone(),
    )));
    let view = saved.view.unwrap();
    let lineage = view.selected_lineage_id().unwrap().clone();
    let source = view.selected_source_id().unwrap().clone();
    let mut h = Harness::new();
    h.viewport_size = size;
    h.context.enable_accesskit();
    h.app.search_query = "灯箱".into();
    h.results
        .send(ok(engine.execute(Command::Search("灯箱".into()))))
        .unwrap();
    let select = activate_result_from_keyboard(&mut h, line);
    let selected = ok(engine.execute(select));
    let hit = selected.view.as_ref().unwrap().selected_excerpt().unwrap();
    assert_eq!(hit.start, body.find(line).unwrap());
    h.results.send(selected).unwrap();
    assert_focus(&mut h, Role::Button, "View original");
    h.frame(false, press(Key::Tab, Modifiers::SHIFT))
        .drop_without_applying_deltas();
    assert_focus(&mut h, Role::Button, "Edit note…");
    let edit = enter(&mut h);
    assert!(matches!(edit, Command::EditSearchLine(_, start) if start == body.find(line).unwrap()));
    h.results.send(ok(engine.execute(edit))).unwrap();

    // Inspect the first visible frame, then type without another Tab or mouse click.
    let first = h.frame(false, vec![]);
    let id = egui::Id::new(NOTE_BODY_ID);
    assert!(h.context.memory(|m| m.has_focus(id)));
    let cursor = egui::TextEdit::load_state(&h.context, id)
        .unwrap()
        .cursor
        .char_range()
        .unwrap();
    let at = body.rfind("灯箱").unwrap();
    assert!(cursor.is_empty());
    assert_eq!(cursor.primary.index.0, body[..at].chars().count());
    let (clip, target) = editor_position_in_frame(&first, &body, "灯箱");
    assert!(clip.contains(target));
    assert_editor_highlights(first, &body, &[("灯箱", at)]);
    let mut typed = body.clone();
    typed.insert_str(at, "补🌱");
    assert_editor_highlights(
        h.frame(false, vec![egui::Event::Text("补🌱".into())]),
        &typed,
        &[("灯箱", at + "补🌱".len())],
    );
    for button in ["Save correction", "Discard draft"] {
        h.frame(false, press(Key::Tab, Modifiers::NONE))
            .drop_without_applying_deltas();
        assert_focus(&mut h, Role::Button, button);
    }
    h.frame(false, press(Key::Enter, Modifiers::NONE))
        .drop_without_applying_deltas();
    assert!(h.app.note_draft.is_none());
    assert_focus(&mut h, Role::Button, "Edit note…");

    // Activate that same button after another instance has corrected the note.
    let mut writer = fixture.engine();
    ok(writer.execute(if encrypted {
        Command::OpenEncrypted
    } else {
        Command::OpenPlain
    }));
    let updated = "灯箱改交北门。";
    ok(writer.execute(Command::CorrectNote(lineage, source, updated.into())));
    let retry = enter(&mut h);
    assert!(matches!(retry, Command::EditSearchLine(..)));
    let refreshed = ok(engine.execute(retry));
    assert!(refreshed.original.is_none() && refreshed.edit_position.is_none());
    let view = refreshed.view.as_ref().unwrap();
    assert_eq!(view.versions().len(), 2);
    assert!(view.selected_excerpt().is_none());
    h.results.send(refreshed).unwrap();
    let title = format!("灯会备忘 · v2 · bytes 0..{}", updated.len());
    assert_focus(&mut h, Role::Link, &title);
    assert!(h.app.note_draft.is_none());
    let text = painted(&mut h);
    assert!(text.contains(updated) && !text.contains(line));
}

#[test]
fn edit_highlights_follow_only_the_chosen_occurrences_through_typing_and_paste() {
    let line = "云杉合唱周，溪桥队的铜铃盒领取地点为白帆厅南门。";
    let prefix = format!(
        "云杉合唱周，溪桥队借用铜铃盒。\r\n{}\r\n",
        "排练🌉".repeat(290)
    );
    let body = format!("{prefix}{line}");
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        let mut h = Harness::new();
        h.results
            .send(ok(engine.execute(Command::SaveNote(
                NoteFormat::Text,
                None,
                body.clone(),
            ))))
            .unwrap();
        select_line(
            &mut h,
            |c| engine.execute(c),
            "云杉合唱 溪桥队 铜铃盒",
            line,
        );
        h.click("Edit note…").drop_without_applying_deltas();
        h.results
            .send(ok(engine.execute(h.commands.try_recv().unwrap())))
            .unwrap();
        let terms = ["云杉合唱", "溪桥队", "铜铃盒"];
        let hits = |s: &str| terms.map(|word| (word, s.rfind(word).unwrap()));
        assert_editor_highlights(h.frame(false, vec![]), &body, &hits(&body));
        assert_visible(&mut h, &body, "溪桥队");

        // Typing at the initial caret must insert, never replace the first term.
        h.context
            .memory_mut(|m| m.request_focus(egui::Id::new(NOTE_BODY_ID)));
        let typed = format!("{prefix}补充🌱{line}");
        assert_editor_highlights(
            h.frame(false, vec![egui::Event::Text("补充🌱".into())]),
            &typed,
            &hits(&typed),
        );
        let inserted = format!("{prefix}补充🌱{line}\n{line}");
        let frame = h.frame(false, vec![egui::Event::Paste(format!("{line}\n"))]);
        assert_editor_highlights(frame, &inserted, &hits(&inserted));
        // A mutation inside the first match invalidates only that match.
        let start = inserted[..inserted.rfind(line).unwrap()].chars().count();
        select_editor_chars(&h, start + 1..start + 2);
        let changed = format!("{prefix}补充🌱{line}\n{}", line.replace("云杉", "云松林"));
        let frame = h.frame(false, vec![egui::Event::Paste("松林".into())]);
        assert_editor_highlights(frame, &changed, &hits(&changed)[1..]);
        // A complete replacement must never leave stale offsets in a shorter draft.
        select_editor_chars(&h, 0..changed.chars().count());
        let frame = h.frame(false, vec![egui::Event::Paste("铜铃盒".into())]);
        assert_editor_highlights(frame, "铜铃盒", &[]);
        h.click("Discard draft").drop_without_applying_deltas();
        assert!(h.app.note_draft.is_none());
        h.no_command();
    }
}

#[test]
fn edit_highlights_at_byte_zero_allow_inserting_and_clearing_the_entire_draft() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ok(engine.execute(Command::OpenPlain));
    let body = "溪桥队在南门集合。";
    let mut h = Harness::new();
    h.results
        .send(ok(engine.execute(Command::SaveNote(
            NoteFormat::Text,
            None,
            body.into(),
        ))))
        .unwrap();
    select_line(&mut h, |c| engine.execute(c), "溪桥队", body);
    h.click("Edit note…").drop_without_applying_deltas();
    h.results
        .send(ok(engine.execute(h.commands.try_recv().unwrap())))
        .unwrap();
    assert_editor_highlights(h.frame(false, vec![]), body, &[("溪桥队", 0)]);
    h.context
        .memory_mut(|m| m.request_focus(egui::Id::new(NOTE_BODY_ID)));
    let typed = format!("🌱{body}");
    let frame = h.frame(false, vec![egui::Event::Text("🌱".into())]);
    assert_editor_highlights(frame, &typed, &[("溪桥队", "🌱".len())]);
    select_editor_chars(&h, 0..typed.chars().count());
    let frame = h.frame(false, vec![egui::Event::Cut]);
    assert!(painted_text(&frame).contains("Enter some text"));
    frame.drop_without_applying_deltas();
    // With an empty buffer egui paints the placeholder on the input frame.
    paste(&mut h, body);
    assert_editor_highlights(h.frame(false, vec![]), body, &[]);
    h.no_command();
}

#[test]
fn edit_hint_matches_the_first_screen_for_title_both_lines_and_paging() {
    let first = "领用灯箱请登记。";
    let last = "归还灯箱请到南门。";
    let body = format!("{first}\n{}\n{last}", "手工纸🌉".repeat(300));
    let title = "青岚灯会｜周六收场备忘";
    let link = format!("{title} · v1 · bytes 0..{}", body.len());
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
            Some(NonEmptyText::new(title).unwrap()),
            body.clone(),
        )));
        let mut h = Harness::new();
        let late = body[..body.rfind("灯箱").unwrap()].chars().count();
        for (target, original, back, expected) in [
            (link.as_str(), false, false, 0),
            (first, false, false, 2),
            (last, false, false, late),
            (last, false, true, 0),
            (last, true, false, late),
            (last, true, true, 0),
        ] {
            h.app.search_query = "灯箱".into();
            h.results
                .send(ok(engine.execute(Command::Search("灯箱".into()))))
                .unwrap();
            h.viewport_size = egui::vec2(760.0, 520.0);
            let frame = h.frame(false, vec![]);
            visible_label(&frame, NOTE_GUIDE);
            visible_label(&frame, EDIT_START);
            visible_label(&frame, "Edit note…");
            frame.drop_without_applying_deltas();
            h.viewport_size = egui::vec2(1080.0, 720.0);
            h.click(target).drop_without_applying_deltas();
            h.results
                .send(ok(engine.execute(h.commands.try_recv().unwrap())))
                .unwrap();
            h.app.search_query = "尚未提交".into();
            if original {
                h.click("View original").drop_without_applying_deltas();
                h.results
                    .send(ok(engine.execute(h.commands.try_recv().unwrap())))
                    .unwrap();
            }
            if back {
                h.click("上一段 · Back").drop_without_applying_deltas();
                h.no_command();
            }
            h.viewport_size = egui::vec2(760.0, 520.0);
            let frame = h.frame(false, vec![]);
            visible_label(&frame, if expected == 0 { EDIT_START } else { EDIT_LINE });
            visible_label(&frame, "Edit note…");
            let text = painted_text(&frame);
            assert_eq!(text.contains(EDIT_START), expected == 0);
            assert_eq!(text.contains(EDIT_LINE), expected != 0);
            frame.drop_without_applying_deltas();
            h.click("Edit note…").drop_without_applying_deltas();
            let draft = ok(engine.execute(h.commands.try_recv().unwrap()));
            assert_eq!(
                draft.edit_position.as_ref().map(|p| p.cursor_char),
                Some(expected)
            );
            h.results.send(draft).unwrap();
            if expected == 0 {
                // Ordinary editing may use a sizing pass before displaying the modal.
                painted(&mut h);
            }
            let (clip, pos) = editor_position(&mut h, &body, last);
            assert_eq!(clip.contains(pos), expected == late);
            assert_visible(&mut h, &body, if expected == late { last } else { first });
            let hits = if expected == 0 {
                Vec::new()
            } else {
                vec![("灯箱", body.char_indices().nth(expected).unwrap().0)]
            };
            assert_editor_highlights(h.frame(false, vec![]), &body, &hits);
            h.click("Discard draft").drop_without_applying_deltas();
            h.no_command();
        }
    }
}

#[test]
fn edit_hint_requires_a_current_note_with_a_clickable_body_hit() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ok(engine.execute(Command::OpenPlain));
    let saved = ok(engine.execute(Command::SaveNote(
        NoteFormat::Text,
        Some(NonEmptyText::new("周六备忘").unwrap()),
        "旧地点".into(),
    )))
    .view
    .unwrap();
    let base = saved.selected_source_id().unwrap().clone();
    ok(engine.execute(Command::CorrectNote(
        saved.selected_lineage_id().unwrap().clone(),
        base.clone(),
        "器材还到南门".into(),
    )));
    let mut h = Harness::new();
    let mut check = |snapshot: Snapshot, guide: bool, top: bool| {
        h.results.send(snapshot).unwrap();
        let text = painted(&mut h);
        assert_eq!(text.contains(NOTE_GUIDE), guide);
        assert_eq!(text.contains(EDIT_START), top);
        assert!(!text.contains(EDIT_LINE));
        h.no_command();
    };
    check(
        ok(engine.execute(Command::Search("周六备忘".into()))),
        false,
        false,
    );
    check(
        ok(engine.execute(Command::Search("南门".into()))),
        true,
        true,
    );
    check(
        ok(engine.execute(Command::SelectVersion(base))),
        false,
        false,
    );
    ok(engine.execute(Command::Import(fixture.input("器材还到北门"))));
    check(
        ok(engine.execute(Command::Search("北门".into()))),
        false,
        false,
    );
    let mixed = ok(engine.execute(Command::Search("器材".into())));
    let results = mixed.view.as_ref().unwrap().search_results();
    assert_eq!(results.len(), 2);
    assert_eq!(results.iter().filter(|hit| hit.is_note()).count(), 1);
    check(mixed, true, false);
    let mut blocked = ok(engine.execute(Command::Search("南门".into())));
    blocked.recovery_known = false;
    check(blocked, false, false);
}

#[test]
fn edit_hit_saves_only_the_changed_word_and_reopens_exact_history_in_both_modes() {
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        let body = long_note();
        let mut h = Harness::new();
        let saved = ok(engine.execute(Command::SaveNote(NoteFormat::Markdown, None, body.clone())));
        let base = saved
            .view
            .as_ref()
            .unwrap()
            .selected_source_id()
            .unwrap()
            .clone();
        h.results.send(saved).unwrap();
        select_line(&mut h, |c| engine.execute(c), "紫藤票", TARGET);
        h.click("Edit note…").drop_without_applying_deltas();
        let loads = fixture.provider.key_loads();
        let draft = ok(engine.execute(h.commands.try_recv().unwrap()));
        assert_eq!(fixture.provider.key_loads() - loads, usize::from(encrypted));
        assert_eq!(draft.original.as_ref().unwrap().params().source_id, base);
        h.results.send(draft).unwrap();
        for _ in 0..3 {
            assert_visible(&mut h, &body, "紫藤票");
        }
        h.context
            .memory_mut(|m| m.request_focus(egui::Id::new(NOTE_BODY_ID)));
        let mut events = Vec::new();
        for _ in "紫藤票".chars() {
            for pressed in [true, false] {
                events.push(egui::Event::Key {
                    key: egui::Key::Delete,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                });
            }
        }
        events.push(egui::Event::Paste("青玉凭条".into()));
        let corrected = body.replace("紫藤票", "青玉凭条");
        assert_editor_highlights(h.frame(false, events), &corrected, &[]);
        assert_visible(&mut h, &corrected, "青玉凭条");
        h.click("Save correction").drop_without_applying_deltas();
        let command = h.commands.try_recv().unwrap();
        assert!(matches!(&command, Command::CorrectNote(_, id, text)
            if id == &base && text.as_bytes() == corrected.as_bytes()));
        let saved = ok(engine.execute(command));
        assert!(saved.capture_completed);
        h.results.send(saved).unwrap();
        painted(&mut h);
        assert!(h.app.note_draft.is_none());
        drop(engine);
        let mut reopened = fixture.engine();
        let view = ok(reopened.execute(if encrypted {
            Command::OpenEncrypted
        } else {
            Command::OpenPlain
        }))
        .view
        .unwrap();
        assert_eq!(view.versions().len(), 2);
        let current = view.selected_version().unwrap();
        assert_eq!(current.version().get(), 2);
        let previous = ok(reopened.execute(Command::Search("紫藤票".into())));
        assert!(previous.view.unwrap().search_results().is_empty());
        let new = ok(reopened.execute(Command::Search("青玉凭条".into())))
            .view
            .unwrap();
        let [hit] = new.search_results() else {
            panic!("expected only the correction")
        };
        assert_eq!(hit.source_id(), current.source_id());
        assert_eq!(hit.content().as_str().as_bytes(), corrected.as_bytes());
        for (id, expected) in [(current.source_id(), &corrected), (&base, &body)] {
            ok(reopened.execute(Command::SelectVersion(id.clone())));
            let read = ok(reopened.execute(Command::ReadOriginal { edit: false }));
            let original = read.original.unwrap();
            assert_eq!(&original.params().source_id, id);
            assert_eq!(
                original.params().content.as_str().as_bytes(),
                expected.as_bytes()
            );
        }
    }
}

#[test]
fn edit_hit_from_original_scrolls_once_and_discard_does_not_move_another_note() {
    let line = format!("{}紫藤票。", "长廊".repeat(178));
    let body = format!("{line}\r\n结束。");
    let other = long_note().replace("紫藤票", "木棉票");
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        let mut h = Harness::new();
        h.viewport_size = egui::vec2(980.0, 940.0);
        ok(engine.execute(Command::SaveNote(
            NoteFormat::Text,
            Some(NonEmptyText::new("另一份").unwrap()),
            other.clone(),
        )));
        let saved = ok(engine.execute(Command::SaveNote(NoteFormat::Text, None, body.clone())));
        let id = saved
            .view
            .as_ref()
            .unwrap()
            .selected_source_id()
            .unwrap()
            .clone();
        h.results.send(saved).unwrap();
        select_line(&mut h, |c| engine.execute(c), "紫藤票", &line);
        h.click("View original").drop_without_applying_deltas();
        h.results
            .send(ok(engine.execute(h.commands.try_recv().unwrap())))
            .unwrap();
        assert!(painted(&mut h).contains("已打开原文"));
        h.click("Edit note…").drop_without_applying_deltas();
        h.viewport_size = egui::vec2(760.0, 520.0);
        // Force a single preview line to wrap beyond the editor viewport.
        h.context.all_styles_mut(|style| {
            style
                .text_styles
                .get_mut(&egui::TextStyle::Body)
                .unwrap()
                .size = 24.0;
        });
        h.results
            .send(ok(engine.execute(h.commands.try_recv().unwrap())))
            .unwrap();
        for _ in 0..2 {
            assert_visible(&mut h, &body, "紫藤票");
        }
        let expected = [("紫藤票", body.find("紫藤票").unwrap())];
        assert_editor_highlights(h.frame(false, vec![]), &body, &expected);
        let (clip, first) = editor_position(&mut h, &body, &line);
        assert!(!clip.contains(first));
        h.frame(
            false,
            vec![
                egui::Event::PointerMoved(clip.center()),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Page,
                    delta: egui::vec2(0.0, 4.0),
                    phase: egui::TouchPhase::Move,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        )
        .drop_without_applying_deltas();
        for _ in 0..20 {
            h.frame(false, vec![]).drop_without_applying_deltas();
        }
        assert_visible(&mut h, &body, &line);
        let (clip, hit) = editor_position(&mut h, &body, "紫藤票");
        assert!(!clip.contains(hit));
        assert_editor_highlights(h.frame(false, vec![]), &body, &expected);
        let Some(NoteDraft::Correction { body: draft, .. }) = &mut h.app.note_draft else {
            panic!("missing draft")
        };
        draft.push_str("未保存");
        h.click("Discard draft").drop_without_applying_deltas();
        h.no_command();
        assert!(h.app.note_draft.is_none());
        let read = ok(engine.execute(Command::ReadOriginal { edit: false }));
        assert_eq!(read.view.unwrap().versions().len(), 1);
        let original = read.original.unwrap();
        assert_eq!(original.params().source_id, id);
        assert_eq!(original.params().content.as_str(), body);

        // Discard again with the scroll area at the hit, not at the top.
        h.click("Edit note…").drop_without_applying_deltas();
        h.results
            .send(ok(engine.execute(h.commands.try_recv().unwrap())))
            .unwrap();
        assert_visible(&mut h, &body, "紫藤票");
        h.click("Discard draft").drop_without_applying_deltas();
        h.no_command();
        h.viewport_size = egui::vec2(1080.0, 720.0);
        h.click("另一份").drop_without_applying_deltas();
        h.results
            .send(ok(engine.execute(h.commands.try_recv().unwrap())))
            .unwrap();
        h.click("Edit note…").drop_without_applying_deltas();
        let edit = h.commands.try_recv().unwrap();
        assert!(matches!(edit, Command::ReadOriginal { edit: true }));
        h.results.send(ok(engine.execute(edit))).unwrap();
        painted(&mut h);
        assert_visible(&mut h, &other, "清单");
        assert_editor_highlights(h.frame(false, vec![]), &other, &[]);
        let (clip, hit) = editor_position(&mut h, &other, "木棉票");
        assert!(!clip.contains(hit));
    }
}

#[test]
fn edit_hit_rechecks_current_version_before_open_and_again_at_save() {
    for encrypted in [false, true] {
        let fixture = Fixture::new();
        let mut engine = fixture.engine();
        if encrypted {
            ready(&mut engine);
        } else {
            ok(engine.execute(Command::OpenPlain));
        }
        let mut h = Harness::new();
        let saved = ok(engine.execute(Command::SaveNote(NoteFormat::Text, None, long_note())));
        let view = saved.view.as_ref().unwrap();
        let lineage = view.selected_lineage_id().unwrap().clone();
        let base = view.selected_source_id().unwrap().clone();
        h.results.send(saved).unwrap();
        select_line(&mut h, |c| engine.execute(c), "紫藤票", TARGET);
        let mut writer = fixture.engine();
        ok(writer.execute(if encrypted {
            Command::OpenEncrypted
        } else {
            Command::OpenPlain
        }));
        let v2 = "紫藤票改由南门发放。";
        let changed = ok(writer.execute(Command::CorrectNote(lineage.clone(), base, v2.into())));
        let current = changed.view.unwrap().selected_source_id().unwrap().clone();
        h.click("Edit note…").drop_without_applying_deltas();
        let refreshed = ok(engine.execute(h.commands.try_recv().unwrap()));
        assert!(refreshed.edit_position.is_none() && refreshed.original.is_none());
        let view = refreshed.view.as_ref().unwrap();
        assert!(view.selected_excerpt().is_none());
        assert_eq!(view.selected_source_id(), Some(&current));
        h.results.send(refreshed).unwrap();
        let text = painted(&mut h);
        assert!(text.contains("Source changed") && text.contains(v2) && !text.contains(TARGET));
        assert!(h.app.note_draft.is_none());

        h.click(v2).drop_without_applying_deltas();
        h.results
            .send(ok(engine.execute(h.commands.try_recv().unwrap())))
            .unwrap();
        h.click("Edit note…").drop_without_applying_deltas();
        h.results
            .send(ok(engine.execute(h.commands.try_recv().unwrap())))
            .unwrap();
        painted(&mut h);
        let Some(NoteDraft::Correction { body, base, .. }) = &mut h.app.note_draft else {
            panic!("missing current draft")
        };
        assert_eq!(*base, current);
        assert_eq!(body, v2);
        body.push_str("本地修改。");
        let v3 = "改由北门发放。";
        ok(writer.execute(Command::CorrectNote(lineage, current, v3.into())));
        h.click("Save correction").drop_without_applying_deltas();
        let failed = engine.execute(h.commands.try_recv().unwrap());
        assert_eq!(
            failed
                .error
                .as_ref()
                .unwrap()
                .application_failure()
                .unwrap()
                .reason(),
            ApplicationErrorReason::NoteVersionChanged
        );
        assert!(!failed.capture_completed && !failed.holds_original);
        h.results.send(failed).unwrap();
        painted(&mut h);
        assert_editor_highlights(h.frame(false, vec![]), &format!("{v2}本地修改。"), &[]);
        assert!(
            matches!(&h.app.note_draft, Some(NoteDraft::Correction{body, ..}) if body.ends_with("本地修改。"))
        );
        let verified = ok(writer.execute(Command::ReadOriginal { edit: false }));
        assert_eq!(verified.view.unwrap().versions().len(), 3);
        assert_eq!(verified.original.unwrap().params().content.as_str(), v3);
        h.no_command();
    }
}

#[test]
fn edit_hit_denial_withdraws_original_and_does_not_retry() {
    use radishmemory_source_vault::SourceVaultErrorCode;
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    ready(&mut engine);
    let mut h = Harness::new();
    h.results
        .send(ok(engine.execute(Command::SaveNote(
            NoteFormat::Text,
            None,
            long_note(),
        ))))
        .unwrap();
    select_line(&mut h, |c| engine.execute(c), "紫藤票", TARGET);
    h.click("View original").drop_without_applying_deltas();
    h.results
        .send(ok(engine.execute(h.commands.try_recv().unwrap())))
        .unwrap();
    assert!(painted(&mut h).contains("已打开原文"));
    let loads = fixture.provider.key_loads();
    fixture
        .provider
        .fail_on_key_load_with(loads + 1, SourceVaultErrorCode::KeyStoreDenied);
    h.click("Edit note…").drop_without_applying_deltas();
    assert!(!painted(&mut h).contains(TARGET));
    let failed = engine.execute(h.commands.try_recv().unwrap());
    assert!(failed.view.is_none() && failed.original.is_none() && failed.edit_position.is_none());
    h.results.send(failed).unwrap();
    for _ in 0..2 {
        let text = painted(&mut h);
        assert!(text.contains("KeyStoreDenied") && !text.contains(TARGET));
        assert!(h.app.note_draft.is_none() && h.app.state.original.is_none());
        h.no_command();
    }
    assert_eq!(fixture.provider.key_loads(), loads + 1);
}
