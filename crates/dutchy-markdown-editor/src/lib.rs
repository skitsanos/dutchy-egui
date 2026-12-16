//! Block editing for host-owned Markdown. Keep one editor per document.
mod blocks;
use dutchy_egui::{LinkPolicy, Markdown, MarkdownLink, egui};
use std::ops::Range;

/// Transient presentation state. Use a distinct, stable ID for each open document.
pub struct MarkdownEditor {
    id: egui::Id,
    snapshot: String,
    spans: Vec<Range<usize>>,
    active: Option<usize>,
    source_mode: bool,
    generation: u64,
    focus: bool,
    reparse: bool,
}

#[derive(Default)]
#[non_exhaustive]
pub struct EditorResponse {
    /// True only when the Markdown changed during this pass.
    pub changed: bool,
    /// Host must explicitly handle navigation.
    pub links: Vec<MarkdownLink>,
}

impl MarkdownEditor {
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self {
            id: egui::Id::unique(id),
            snapshot: String::new(),
            spans: vec![],
            active: None,
            source_mode: false,
            generation: 0,
            focus: false,
            reparse: false,
        }
    }

    fn reset(&mut self, text: &str) {
        self.snapshot.clear();
        self.snapshot.push_str(text);
        self.spans = blocks::ranges(text);
        self.active = None;
        self.generation += 1;
        self.focus = false;
    }

    fn replace(&mut self, index: usize, text: &mut String, value: &str) {
        let span = self.spans[index].clone();
        let delta = value.len() as isize - span.len() as isize;
        text.replace_range(span.clone(), value);
        self.snapshot.replace_range(span, value);
        self.spans[index].end = self.spans[index].end.checked_add_signed(delta).unwrap();
        for r in &mut self.spans[index + 1..] {
            r.start = r.start.checked_add_signed(delta).unwrap();
            r.end = r.end.checked_add_signed(delta).unwrap();
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, text: &mut String) -> EditorResponse {
        if std::mem::take(&mut self.reparse) || self.spans.is_empty() || self.snapshot != *text {
            self.reset(text);
        }
        ui.push_id(self.id, |ui| {
            let toggle = if self.source_mode {
                "Live view"
            } else {
                "Edit source"
            };
            if ui.button(toggle).clicked() {
                self.source_mode = !self.source_mode;
                self.reset(text);
                self.focus = self.source_mode;
            }
            ui.separator();
            let mut out = EditorResponse::default();
            if self.source_mode {
                self.field(ui, text);
                out.changed = self.snapshot != *text;
                if out.changed {
                    self.snapshot.clone_from(text);
                }
            } else {
                for i in 0..self.spans.len() {
                    ui.push_id(i, |ui| self.block(ui, text, i, &mut out));
                }
            }
            out
        })
        .inner
    }

    fn field(&mut self, ui: &mut egui::Ui, value: &mut String) {
        let label = ui.label("Markdown");
        let response = ui
            .add(
                egui::TextEdit::multiline(value)
                    .id_salt(self.generation)
                    .desired_width(f32::INFINITY)
                    .desired_rows(1),
            )
            .labelled_by(label.id);
        if std::mem::take(&mut self.focus) {
            response.request_focus();
        }
    }

    fn block(&mut self, ui: &mut egui::Ui, text: &mut String, i: usize, out: &mut EditorResponse) {
        let source = &text[self.spans[i].clone()];
        if self.active == Some(i) {
            let mut value = source.to_owned();
            self.field(ui, &mut value);
            if value != source {
                self.replace(i, text, &value);
                out.changed = true;
            }
            if ui.button("Done").clicked() {
                self.active = None;
                self.reparse = true;
                ui.ctx().request_repaint();
            }
        } else {
            let rendered = Markdown::new((self.id, i), source)
                .links(LinkPolicy::Report)
                .images(false)
                .show(ui);
            out.links.extend(rendered.links);
            if ui.small_button(format!("Edit block {}", i + 1)).clicked() {
                self.active = Some(i);
                self.generation += 1;
                self.focus = true;
                ui.ctx().request_repaint();
            }
        }
    }
}
