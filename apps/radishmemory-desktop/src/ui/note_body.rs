//! Transient search marks in the editable note. Only the String is saved.
use super::{NOTE_BODY_ID, highlighted};
use eframe::egui::{self, TextBuffer, text::CharIndex};
use std::{any::TypeId, cell::RefCell, ops::Range};

fn editor(text: &mut dyn TextBuffer) -> egui::TextEdit<'_> {
    egui::TextEdit::multiline(text)
        .id(egui::Id::new(NOTE_BODY_ID))
        .hint_text("Enter or paste the source text")
        .desired_rows(8)
        .desired_width(f32::INFINITY)
}

pub(super) fn show(
    ui: &mut egui::Ui,
    body: &mut String,
    highlights: Option<&mut Vec<Range<usize>>>,
    initial_cursor: Option<usize>,
    focus_body: bool,
) {
    let Some(hits) = highlights.filter(|hits| !hits.is_empty()) else {
        let output = editor(body).show(ui);
        if focus_body && let Some(index) = initial_cursor {
            position_editor(ui, output, index, true);
        }
        return;
    };
    // egui alternates mutations and layout within a single frame. Share only
    // the ranges for this call, without a second copy of the note.
    let hits = RefCell::new(hits);
    let mut buffer = MarkedBody { body, hits: &hits };
    let mut layout = |ui: &egui::Ui, text: &dyn TextBuffer, width: f32| {
        let mut job = highlighted(ui, text.as_str(), &hits.borrow(), false, false);
        job.wrap.max_width = width;
        job.keep_trailing_whitespace = true;
        let font = egui::FontSelection::Default.resolve(ui.style());
        let height = ui.fonts_mut(|f| f.row_height(&font)) + ui.spacing().extra_text_line_spacing;
        for section in &mut job.sections {
            section.format.line_height = Some(height);
        }
        ui.fonts_mut(|f| f.layout_job(job))
    };
    let output = editor(&mut buffer).layouter(&mut layout).show(ui);
    if let Some(index) = initial_cursor {
        position_editor(ui, output, index, focus_body);
    }
}

fn position_editor(
    ui: &mut egui::Ui,
    mut output: egui::text_edit::TextEditOutput,
    index: usize,
    focus_body: bool,
) {
    let mut cursor = egui::text::CCursor::new(index);
    cursor.prefer_next_row = true;
    let row = output
        .galley
        .pos_from_cursor(cursor)
        .translate(output.galley_pos.to_vec2());
    output
        .state
        .cursor
        .set_char_range(Some(egui::text::CCursorRange::one(cursor)));
    output.state.store(ui.ctx(), output.response.id);
    if focus_body {
        output.response.request_focus();
    }
    ui.scroll_to_rect(row, Some(egui::Align::Center));
    // Apply the actual wrapped layout before the first visible frame.
    ui.ctx()
        .request_discard("reveal the initial caret in the note editor");
}

struct MarkedBody<'a, 'b> {
    body: &'a mut String,
    hits: &'a RefCell<&'b mut Vec<Range<usize>>>,
}

impl MarkedBody<'_, '_> {
    fn replace(&mut self, bytes: Range<usize>, replacement: &str) {
        if bytes.is_empty() && replacement.is_empty() {
            return;
        }
        self.body.replace_range(bytes.clone(), replacement);
        // Use the exact edit, not a diff or a new search: pasting a duplicate
        // next to a hit must not move the mark onto the pasted text.
        self.hits.borrow_mut().retain_mut(|hit| {
            if hit.start >= bytes.end {
                hit.start = hit.start - bytes.len() + replacement.len();
                hit.end = hit.end - bytes.len() + replacement.len();
                true
            } else {
                hit.end <= bytes.start
            }
        });
    }
}

impl TextBuffer for MarkedBody<'_, '_> {
    fn is_mutable(&self) -> bool {
        true
    }

    fn as_str(&self) -> &str {
        self.body
    }

    fn insert_text(&mut self, text: &str, index: CharIndex) -> usize {
        let at = self.byte_index_from_char_index(index).0;
        self.replace(at..at, text);
        text.chars().count()
    }

    fn delete_char_range(&mut self, range: Range<CharIndex>) {
        let start = self.byte_index_from_char_index(range.start).0;
        let end = self.byte_index_from_char_index(range.end).0;
        self.replace(start..end, "");
    }

    fn type_id(&self) -> TypeId {
        TypeId::of::<MarkedBody<'static, 'static>>()
    }
}
