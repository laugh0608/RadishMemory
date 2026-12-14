use super::{UiAction, highlighted};
use crate::controller::{LibraryView, text_excerpt};
use eframe::egui;
use radishmemory_application::SourceArtifact;

struct Page<'a> {
    text: &'a str,
    previous: Option<usize>,
    next: Option<usize>,
    total_bytes: usize,
    scroll_id: (&'static str, &'a str, usize),
    version: u64,
    range: String,
}

pub(super) fn show(
    ui: &mut egui::Ui,
    view: &LibraryView,
    original: Option<&SourceArtifact>,
    original_offset: usize,
) -> Option<UiAction> {
    let excerpt = view.selected_excerpt();
    let page = if let Some(source) = original {
        let source = source.params();
        let body = source.content.as_str();
        let (text, previous, next) = text_excerpt(body, original_offset);
        let end = original_offset + text.len();
        Page {
            text,
            previous,
            next,
            total_bytes: body.len(),
            scroll_id: (
                "source-original",
                source.source_id.as_str(),
                original_offset,
            ),
            version: source.version.get(),
            range: format!(
                "bytes {original_offset}..{end} of {}",
                source.content_length
            ),
        }
    } else {
        let hit = excerpt.as_ref()?;
        Page {
            text: hit.text,
            previous: hit.previous,
            next: hit.next,
            total_bytes: hit.result.content().as_str().len(),
            scroll_id: (
                "source-fragment",
                hit.result.fragment_id().as_str(),
                hit.start,
            ),
            version: hit.result.version().get(),
            range: format!("excerpt bytes {}..{}", hit.byte_start, hit.byte_end),
        }
    };
    let matches = excerpt
        .as_ref()
        .map(|hit| hit.matches(page.text))
        .unwrap_or_default();
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        let (heading, opened) = if original.is_some() {
            ("Original text", "已打开原文")
        } else {
            ("Source fragment", "已打开摘录")
        };
        let selection = ui.visuals().selection;
        ui.label(
            egui::RichText::new(format!("{opened} · v{}", page.version))
                .strong()
                .color(selection.stroke.color)
                .background_color(selection.bg_fill),
        );
        ui.strong(heading);
        if let Some(hit) = &excerpt {
            ui.label(if !matches.is_empty() {
                "本段搜索词已高亮"
            } else if hit.result.title_only() {
                "仅标题匹配"
            } else {
                "本段无可高亮的搜索词"
            });
        }
    });
    ui.small(format!("v{} · {}", page.version, page.range));
    let jump = reading_controls(ui, &page);
    egui::ScrollArea::vertical()
        .id_salt(page.scroll_id)
        .max_height(110.0)
        .show(ui, |ui| {
            ui.label(highlighted(ui, page.text, &matches, false, false));
        });
    jump.map(if original.is_some() {
        UiAction::ShowOriginalExcerpt
    } else {
        UiAction::ShowFragmentExcerpt
    })
}

fn reading_controls(ui: &mut egui::Ui, page: &Page<'_>) -> Option<usize> {
    if page.previous.is_none() && page.next.is_none() {
        return None;
    }
    let mut jump = None;
    ui.horizontal_wrapped(|ui| {
        if let Some(end) = page.next {
            // A literal match can start mid-page. Report the displayed byte position,
            // without counting the whole source or implying earlier text was read.
            let percent = end as u64 * 100 / page.total_bytes as u64;
            ui.strong(format!("还有下文 · 显示至 {percent}%"));
            let selection = ui.visuals().selection;
            let label = egui::RichText::new("继续阅读 · Next")
                .color(selection.stroke.color)
                .strong();
            if ui
                .add(egui::Button::new(label).fill(selection.bg_fill))
                .clicked()
            {
                jump = Some(end);
            }
        } else {
            ui.label("已到末尾 · 100%");
        }
        if let Some(start) = page.previous
            && ui.button("上一段 · Back").clicked()
        {
            jump = Some(start);
        }
    });
    jump
}
