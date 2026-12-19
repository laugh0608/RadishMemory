use super::{
    LibraryView, ResultFocus, Snapshot, UiAction, comparison, highlighted, keyboard_activation,
};
use crate::controller::SearchPreview;
use eframe::egui;
use radishmemory_application::{
    RecallProfile, SourceMatchKind, SourceSearchFilters, SourceSearchResult,
};

pub(super) fn show_miss(ui: &mut egui::Ui, query: &str, filters: SourceSearchFilters) {
    ui.horizontal_wrapped(|ui| {
        ui.strong(if filters == SourceSearchFilters::default() {
            "未找到匹配的资料"
        } else {
            "当前筛选下未找到匹配的资料"
        });
        if query.split_whitespace().nth(1).is_some() {
            ui.label("请核对关键词，保留名称、日期等必要条件。");
        } else {
            ui.label("试试用空格分开关键词，去掉不必要的描述。");
        }
    });
}

pub(super) fn has_line_link(result: &SourceSearchResult, preview: &SearchPreview) -> bool {
    !result.title_only() && preview.first_body_match().is_some()
}

fn partial_hint(
    title_only: bool,
    phrases: &[String],
    title: &str,
    title_matches: &[std::ops::Range<usize>],
) -> String {
    let Some(first) = phrases.first() else {
        let field = if title_only { "标题" } else { "正文" };
        return format!("{field}部分匹配 · 请核对原文");
    };
    // A title-only card also displays the start of the body. It can contain
    // a word that has no support in the title.
    if title_only {
        return format!("标题部分匹配 · 标题不含「{}」", phrases.join("」和「"));
    }
    let in_title = |word: &str| {
        title_matches
            .iter()
            .any(|range| title[range.clone()].contains(word))
    };
    let first_in_title = in_title(first);
    if let [_, second] = phrases
        && first_in_title != in_title(second)
    {
        return if first_in_title {
            format!("正文部分匹配 · 标题含「{first}」，预览中没有「{second}」")
        } else {
            format!("正文部分匹配 · 预览中没有「{first}」，标题含「{second}」")
        };
    }
    let words = phrases.join("」和「");
    if first_in_title {
        format!("正文部分匹配 · 标题含「{words}」，请核对原文")
    } else {
        format!("正文部分匹配 · 预览中没有「{words}」")
    }
}

pub(super) fn show(
    ui: &mut egui::Ui,
    view: &LibraryView,
    state: &Snapshot,
    can_mutate: bool,
    focus: Option<ResultFocus<'_>>,
    action: &mut Option<UiAction>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.heading("Search results");
        let mut links = view
            .search_previews()
            .filter(|(hit, preview)| has_line_link(hit, preview))
            .peekable();
        if links.peek().is_some() {
            let edit_notes = can_mutate
                && ui.is_enabled()
                && view.selected_version().is_none_or(|v| v.current())
                && links.any(|(hit, _)| hit.is_note());
            if edit_notes {
                ui.label("点击高亮行定位正文，笔记可从该行编辑");
            } else {
                ui.small("点击高亮行定位正文");
            }
        }
    });
    if view.search_results().is_empty() {
        ui.label("No local search results to show.");
        return;
    }

    egui::ScrollArea::vertical()
        .id_salt("search-results")
        .show(ui, |ui| {
            let active = view
                .selected_excerpt()
                .map(|excerpt| excerpt.result.fragment_id());
            for (result, preview) in view.search_previews() {
                let mut frame = egui::Frame::group(ui.style());
                if active == Some(result.fragment_id()) {
                    frame = frame.stroke(ui.visuals().selection.stroke);
                }
                frame.show(ui, |ui| {
                    let title_matches = if state.recall_profile == Some(RecallProfile::HanPhraseV2)
                    {
                        preview.title_matches.as_slice()
                    } else {
                        &[]
                    };
                    let title_text = super::source_label(result.title());
                    let label = format!(
                        "{title_text} · v{} · bytes {}..{}",
                        result.version().get(),
                        result.byte_start(),
                        result.byte_end()
                    );
                    let title = highlighted(ui, &label, title_matches, false, false);
                    let restore =
                        matches!(focus, Some(ResultFocus::Link(id)) if id == result.fragment_id());
                    if let Some(open) = result_link(ui, title, result, None, restore) {
                        *action = Some(open);
                    }
                    match result.match_kind() {
                        SourceMatchKind::Title => {
                            ui.small("Title match");
                        }
                        SourceMatchKind::TitleAndBody => {
                            ui.small("Title + text match");
                        }
                        SourceMatchKind::PartialTitle | SourceMatchKind::PartialBody { .. } => {
                            ui.strong(partial_hint(
                                result.title_only(),
                                &preview.unmatched_phrases,
                                title_text,
                                title_matches,
                            ));
                        }
                        SourceMatchKind::Body => {}
                    }
                    if preview.body.len() > 1 {
                        ui.strong("仅显示命中片段");
                    } else if !result.match_kind().is_partial()
                        && preview
                            .body
                            .last()
                            .is_some_and(|part| part.bytes.end < result.content().as_str().len())
                    {
                        ui.strong("预览还有下文，点击标题阅读");
                    }
                    comparison::add_button(ui, view, result, state.holds_original, action);
                    ui.scope(|ui| show_preview(ui, result, preview, action));
                    ui.small(format!(
                        "source {} · fragment {}",
                        result.source_id().as_str(),
                        result.fragment_id().as_str()
                    ));
                });
                ui.add_space(6.0);
            }
        });
}

fn show_preview(
    ui: &mut egui::Ui,
    result: &SourceSearchResult,
    preview: &SearchPreview,
    action: &mut Option<UiAction>,
) {
    let body = result.content().as_str();
    ui.visuals_mut().hyperlink_color = ui.visuals().text_color();
    ui.spacing_mut().item_spacing.y = 0.0;
    for (index, part) in preview.body.iter().enumerate() {
        if index > 0 {
            ui.weak("…");
        }
        for (i, line) in part.lines.iter().enumerate() {
            let before = index == 0 && i == 0 && part.bytes.start > 0;
            let after = index + 1 == preview.body.len()
                && i + 1 == part.lines.len()
                && part.bytes.end < body.len();
            let job = highlighted(ui, &body[line.bytes.clone()], &line.matches, before, after);
            if result.title_only() || line.matches.is_empty() {
                ui.label(job);
            } else if let Some(open) = result_link(ui, job, result, Some(line.bytes.start), false) {
                *action = Some(open);
            }
        }
    }
}

fn result_link(
    ui: &mut egui::Ui,
    text: egui::text::LayoutJob,
    result: &SourceSearchResult,
    preview_start: Option<usize>,
    restore_focus: bool,
) -> Option<UiAction> {
    let link = ui.link(text);
    // egui 0.36 paints selectable links as AccessKit labels. Keep text selection
    // while exposing the same link action for titles and individual hit lines.
    ui.ctx().accesskit_node_builder(link.id, |node| {
        node.set_role(egui::accesskit::Role::Link);
    });
    if restore_focus && link.enabled() {
        link.request_focus();
    }
    if link.gained_focus() {
        link.scroll_to_me(None);
    }
    link.clicked().then(|| UiAction::SelectSearchResult {
        lineage_id: result.lineage_id().clone(),
        source_id: result.source_id().clone(),
        fragment_id: result.fragment_id().clone(),
        preview_start,
        keyboard: keyboard_activation(&link),
    })
}
