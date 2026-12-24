//! Offscreen query editing against a split answer and a misleading same-library hit.
use super::{
    test_support::{Harness, enter, pointer, press},
    *,
};
use crate::worker::tests::{Fixture, ok};

const WEST: &str = "周六，黄枫组已预订风筝材料包。\n领取地点为西楼。";
const EAST: &str = "黄枫组负责门卫，周六，青枫组的风筝材料包领取地点为东楼。";
const TERMS: &str = "黄枫组 风筝材料包 领取地点";
const FILTERS: SourceSearchFilters = SourceSearchFilters {
    entry: Some(SourceEntry::Note),
    media_type: Some(MediaType::TextPlain),
    saved_within: Some(SourceSavedWithin::Week),
};

fn setup(run: &mut impl FnMut(Command) -> Snapshot) -> Identifier {
    run(Command::OpenPlain);
    let save = |title: &str, body: &str| {
        Command::SaveNote(
            NoteFormat::Text,
            Some(NonEmptyText::new(title).unwrap()),
            body.into(),
        )
    };
    let old = run(save("预订记录", "领取地点待定。")).view.unwrap();
    let updated = run(Command::CorrectNote(
        old.selected_lineage_id().unwrap().clone(),
        old.selected_source_id().unwrap().clone(),
        WEST.into(),
    ));
    run(save("值班安排", EAST));
    updated.view.unwrap().selected_source_id().unwrap().clone()
}

fn single_partial(
    h: &mut Harness,
    run: &mut impl FnMut(Command) -> Snapshot,
    query: &str,
    term: &str,
) {
    h.app.search_query = query.into();
    h.app.search_filters = FILTERS;
    h.results.send(run(Command::Refresh)).unwrap();
    h.click("Search").drop_without_applying_deltas();
    let command = h.commands.try_recv().unwrap();
    let Command::Search(submitted) = &command else {
        panic!("expected search from the button");
    };
    assert_eq!(submitted.text, query);
    assert_eq!(submitted.filters, FILTERS);
    let result = run(command);
    let view = result.view.as_ref().unwrap();
    assert_eq!(view.search_results().len(), 1);
    let (hit, preview) = view.search_previews().next().unwrap();
    assert!(hit.match_kind().is_partial());
    assert_eq!(hit.content().as_str(), EAST);
    assert!(preview.unmatched_phrases.iter().any(|word| word == term));
    h.results.send(result).unwrap();
    h.frame(false, vec![]).drop_without_applying_deltas();
    h.no_command();
}

fn point(h: &mut Harness, index: usize) -> egui::Pos2 {
    let frame = h.frame(false, vec![]);
    let position = frame
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::epaint::Shape::Text(t) if t.galley.text() == h.app.search_query => {
                let cursor = egui::text::CCursor::new(index);
                let pos = t.pos + t.galley.pos_from_cursor(cursor).center().to_vec2();
                assert!(s.clip_rect.expand(1.0).contains(pos));
                Some(pos)
            }
            _ => None,
        })
        .unwrap();
    frame.drop_without_applying_deltas();
    position
}

fn drag(h: &mut Harness, start: usize, end: usize) {
    let from = point(h, start);
    let to = point(h, end);
    h.frame(false, pointer(from, true))
        .drop_without_applying_deltas();
    h.frame(false, vec![egui::Event::PointerMoved(to)])
        .drop_without_applying_deltas();
    h.frame(false, pointer(to, false))
        .drop_without_applying_deltas();
}

fn check_selection(h: &mut Harness, query: &str, range: std::ops::Range<usize>) {
    h.frame(false, vec![]).drop_without_applying_deltas();
    assert_eq!(h.app.search_query, query);
    let id = h.context.memory(|m| m.focused()).unwrap();
    let state = egui::TextEdit::load_state(&h.context, id).unwrap();
    let selected = state.cursor.char_range().unwrap().as_sorted_char_range();
    assert_eq!(selected.start.0..selected.end.0, range);
    assert_eq!(h.app.search_filters, FILTERS);
    h.no_command();
}

fn verify_edit(h: &mut Harness, run: &mut impl FnMut(Command) -> Snapshot, west: &Identifier) {
    h.frame(false, press(egui::Key::Backspace, egui::Modifiers::NONE))
        .drop_without_applying_deltas();
    h.no_command();
    let text = format!(" {TERMS}");
    assert_eq!(h.app.search_query, text);
    let command = enter(h);
    let Command::Search(query) = &command else {
        panic!("expected an explicit search")
    };
    assert_eq!(query.text, text);
    assert_eq!(query.filters, FILTERS);
    let found = run(command);
    let results = found.view.as_ref().unwrap().search_results();
    assert_eq!(results.len(), 2);
    assert!(results.iter().all(|r| !r.match_kind().is_partial()));
    // Literal matches include the other group's note. Follow the actual source, not its rank.
    assert!(results.iter().any(|r| r.content().as_str() == EAST));
    let hit = results.iter().find(|r| r.source_id() == west).unwrap();
    assert_eq!(hit.version().get(), 2);
    assert_eq!(hit.content().as_str(), WEST);
    h.results.send(found).unwrap();
    h.click(&format!("预订记录 · v2 · bytes 0..{}", WEST.len()))
        .drop_without_applying_deltas();
    let selected = run(h.commands.try_recv().unwrap());
    let excerpt = selected.view.as_ref().unwrap().selected_excerpt().unwrap();
    assert_eq!(excerpt.result.source_id(), west);
    let start = WEST.find("黄枫组").unwrap();
    assert_eq!(excerpt.byte_start, start as u64);
    assert_eq!(excerpt.byte_end, WEST.len() as u64);
    assert_eq!(excerpt.text, &WEST[start..]);
    h.results.send(selected).unwrap();
    h.click("View original").drop_without_applying_deltas();
    let opened = run(h.commands.try_recv().unwrap());
    let original = opened.original.unwrap();
    assert_eq!(&original.params().source_id, west);
    assert_eq!(original.params().content.as_str(), WEST);
    h.no_command();
}

#[test]
fn partial_result_keeps_the_users_terms_until_they_edit_and_submit() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    let mut run = |cmd| ok(engine.execute(cmd));
    let west = setup(&mut run);
    for prefix in ["请问", "加急"] {
        let mut h = Harness::new();
        h.viewport_size = egui::vec2(760.0, 520.0);
        let query = format!("{prefix} {TERMS}");
        single_partial(&mut h, &mut run, &query, prefix);
        drag(&mut h, 0, 2);
        check_selection(&mut h, &query, 0..2);
        if prefix == "请问" {
            verify_edit(&mut h, &mut run, &west);
        } else {
            // Neither source says 加急. Cancelling the selection must keep that requirement.
            h.frame(false, press(egui::Key::ArrowRight, egui::Modifiers::NONE))
                .drop_without_applying_deltas();
            check_selection(&mut h, &query, 2..2);
        }
    }
}

#[test]
fn editing_the_second_occurrence_preserves_the_first_and_the_pinned_result() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    let mut run = |cmd| ok(engine.execute(cmd));
    setup(&mut run);
    let mut h = Harness::new();
    let query = format!("请问 请问 {TERMS}");
    single_partial(&mut h, &mut run, &query, "请问");
    drag(&mut h, 3, 5);
    check_selection(&mut h, &query, 3..5);
    let frame = h.frame(false, vec![egui::Event::Text("加急".into())]);
    let draft = format!("请问 加急 {TERMS}");
    assert_eq!(h.app.search_query, draft);
    assert!(test_support::painted_text(&frame).contains("预览中没有「请问」"));
    frame.drop_without_applying_deltas();
    h.no_command();

    // An old card may still open its pinned source, but cannot restore the submitted query.
    h.click(&format!("值班安排 · v1 · bytes 0..{}", EAST.len()))
        .drop_without_applying_deltas();
    let command = h.commands.try_recv().unwrap();
    assert!(matches!(command, Command::SelectResult(..)));
    let selected = run(command);
    let view = selected.view.as_ref().unwrap();
    let excerpt = view.selected_excerpt().unwrap();
    assert_eq!(
        excerpt.result.source_id(),
        view.search_results()[0].source_id()
    );
    assert_eq!(excerpt.result.content().as_str(), EAST);
    h.results.send(selected).unwrap();
    h.frame(false, vec![]).drop_without_applying_deltas();
    assert_eq!(h.app.search_query, draft);
    assert_eq!(h.app.search_filters, FILTERS);
    h.no_command();
}
