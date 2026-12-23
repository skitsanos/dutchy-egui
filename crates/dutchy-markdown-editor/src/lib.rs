//! Continuous editing of host-owned Markdown. Keep one editor per document.
mod commands;
mod emphasis;
mod layout;
mod lists;
mod opening;
mod projection;
mod tasks;
mod viewport;

use dutchy_egui::{
    MarkdownLink, Theme,
    egui::{
        self, Frame, Key, Modifiers, TextEdit, Ui,
        text::{CCursor, CCursorRange},
    },
    tokens::space,
};
use projection::{Projection, View};

/// Presentation state for one document with a stable, unique ID.
pub struct MarkdownEditor {
    id: egui::Id,
    snapshot: String,
    opening_sample: String,
    source_mode: bool,
    selection: Option<CCursorRange>,
    cut: Option<lists::Cut>,
    projection: Option<Projection>,
}

/// What one pass of [`MarkdownEditor::show`] changed or requested.
#[derive(Default)]
#[non_exhaustive]
pub struct EditorResponse {
    /// True only when the Markdown changed during this pass.
    pub changed: bool,
    /// Host must explicitly handle navigation.
    pub links: Vec<MarkdownLink>,
}

impl MarkdownEditor {
    /// Create the state for one document. Reuse it across frames.
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self {
            id: egui::Id::unique(id),
            snapshot: String::new(),
            opening_sample: String::new(),
            source_mode: false,
            selection: None,
            cut: None,
            projection: None,
        }
    }

    /// Edit a single continuous document. The host supplies scrolling and storage.
    pub fn show(&mut self, ui: &mut Ui, text: &mut String) -> EditorResponse {
        if let Some(end) = self.opening_len(ui, text) {
            return self.show_opening(ui, text, end);
        }
        self.opening_sample.clear();
        self.show_document(ui, text)
    }

    fn show_document(&mut self, ui: &mut Ui, text: &mut String) -> EditorResponse {
        let id = self.id.with("document");
        if self.snapshot != *text {
            self.snapshot.clone_from(text);
            self.selection = None;
            self.cut = None;
            egui::text_edit::TextEditState::default().store(ui.ctx(), id);
        }
        let focused = ui.is_enabled() && ui.memory(|m| m.has_focus(id));
        let previous = self.source_mode;
        let action = ui
            .push_id(self.id, |ui| {
                commands::toolbar(ui, &mut self.source_mode, focused)
            })
            .inner;
        ui.separator();
        ui.add_space(space::SM);
        let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        let selection = self
            .selection
            .or_else(|| state.cursor.char_range())
            .unwrap_or_else(|| CCursorRange::one(CCursor::new(0)));
        let commands = focused && !self.source_mode && action.is_none();
        let split = if commands && self.cut.is_none() {
            self.projection
                .as_mut()
                .and_then(|p| p.enter(ui, text, selection))
        } else {
            None
        };
        let handled = split.is_some();
        let (lock_tab, edit) = if let Some(edit) = split {
            (edit.is_some(), edit)
        } else if commands {
            if self.cut.is_none()
                && !lists::has_command(ui, text, selection)
                && let Some(lock) = self
                    .projection
                    .as_ref()
                    .and_then(|p| p.list_line(text, selection.as_sorted_char_range().start.0))
            {
                (lock, None)
            } else {
                lists::input(ui, text, selection, &mut self.cut)
            }
        } else {
            self.cut = None;
            (false, None)
        };
        let restore = action.is_some() || previous != self.source_mode;
        if restore || edit.is_some() {
            if action.is_some() || edit.is_some() {
                checkpoint(&mut state, selection, text);
            }
            let next = match (action, edit) {
                (Some(marker), _) => commands::wrap(text, selection, marker),
                (_, Some(edit)) => edit.apply(text),
                _ => selection,
            };
            self.selection = Some(next);
            state.cursor.set_char_range(Some(next));
            state.store(ui.ctx(), id);
            ui.ctx().request_repaint();
        }
        // Undo and redo restore exact snapshots, including hand-authored numbering.
        let history = ui.input(|input| input.events.iter().any(|e| matches!(e,
            egui::Event::Key { key: Key::Z | Key::Y, modifiers, pressed:true, .. } if modifiers.command)));
        let links = self.field(ui, id, text, lock_tab);
        // A toolbar click surrenders the field's focus during its response.
        // Restore the selection after TextEdit has processed that click.
        if restore {
            ui.memory_mut(|m| m.request_focus(id));
            let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
            state.cursor.set_char_range(self.selection);
            state.store(ui.ctx(), id);
            ui.ctx().request_repaint();
        }
        if !self.source_mode
            && !handled
            && !history
            && self.snapshot != *text
            && projection::inline_change(&self.snapshot, text).is_none()
            && let Some(next) =
                lists::renumber(&self.snapshot, text, self.selection.unwrap_or_default())
        {
            self.selection = Some(next);
            let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
            state.cursor.set_char_range(Some(next));
            state.store(ui.ctx(), id);
            ui.ctx().request_repaint();
        }
        let changed = self.snapshot != *text;
        if changed {
            self.snapshot.clone_from(text);
        }
        EditorResponse { changed, links }
    }

    fn field(
        &mut self,
        ui: &mut Ui,
        id: egui::Id,
        text: &mut String,
        lock_tab: bool,
    ) -> Vec<MarkdownLink> {
        let palette = Theme::from_context(ui.ctx()).palette;
        let focused = ui.is_enabled() && ui.memory(|m| m.has_focus(id));
        let cursor = TextEdit::load_state(ui.ctx(), id).and_then(|s| s.cursor.char_range());
        let index = cursor.filter(|_| focused).map(|c| c.primary.index.0);
        let activate = focused
            && !self.source_mode
            && ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter));
        let window = projection::Window::new(ui);
        let large_selection = focused && projection::selection::large(ui, cursor);
        let mut pending = None;
        let mut layouter = |ui: &Ui, buffer: &dyn egui::TextBuffer, width: f32| {
            let source = buffer.as_str();
            let caret = index.map(|i| commands::byte(source, i));
            let view = if self.source_mode {
                View::Source
            } else {
                View::Live { caret }
            };
            let held = Projection::in_window(
                &mut self.projection,
                source,
                view,
                palette,
                ui,
                width,
                window.at(caret),
            );
            // Replacement can invoke the layouter again in the same frame.
            // Only the last layout will be returned by TextEdit.
            if large_selection && held.has_estimates() {
                pending = self.projection.take();
                pending.as_mut().unwrap().take_rows()
            } else {
                pending = None;
                held.galley.clone()
            }
        };
        let start = viewport::begin(ui);
        let mut output = TextEdit::multiline(text)
            .id(id)
            .lock_focus(lock_tab)
            .frame(Frame::NONE)
            .desired_width(f32::INFINITY)
            .desired_rows(5)
            .cursor_at_end(false)
            .hint_text("Start writing…")
            .layouter(&mut layouter)
            .show(ui);
        viewport::finish(ui, start, &output);
        if let Some(mut p) = pending {
            p.restore_rows(&mut output.galley);
            self.projection = Some(p);
        }
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_label("Markdown");
            node.set_description("Command or Control plus Enter requests the link at the caret.");
        });
        if let Some(projection) = &self.projection {
            tasks::navigate(ui, &mut output, &projection.tasks);
        }
        if output.response.has_focus() {
            self.selection = output.state.cursor.char_range();
        }
        if output.response.has_focus() != focused
            || (focused && output.state.cursor.char_range() != cursor)
        {
            ui.ctx().request_repaint();
        }
        let Some(projection) = &self.projection else {
            return vec![];
        };
        let boxes = tasks::show(ui, &output, &projection.tasks, text);
        // A press on a box makes the field release focus. Hand it back only
        // when the field held it, so an unfocused editor keeps its caret.
        if focused && boxes.pressed {
            output.response.request_focus();
        }
        if let Some(offset) = boxes.toggled {
            let mut state = output.state.clone();
            let saved = self.selection.unwrap_or_default();
            let mut history = state.undoer();
            history.add_undo(&(saved, text.clone()));
            let mark = if &text[offset..offset + 1] == " " {
                "x"
            } else {
                " "
            };
            text.replace_range(offset..offset + 1, mark);
            // The checkbox edits outside TextEdit, possibly without focus.
            // Feed the change to clear redo, then close the group before typing.
            let toggled = (saved, text.clone());
            history.feed_state(ui.input(|i| i.time), &toggled);
            history.add_undo(&toggled);
            state.set_undoer(history);
            if focused {
                state.cursor.set_char_range(Some(saved));
                output.response.request_focus();
            }
            state.store(ui.ctx(), id);
            ui.ctx().request_repaint();
            return vec![];
        }
        let clicked = output.response.clicked() && ui.input(|i| i.modifiers.command);
        if !(clicked || activate) {
            return vec![];
        }
        let Some(range) = output.cursor_range else {
            return vec![];
        };
        let position = commands::byte(text, range.primary.index.0);
        projection.links_at(position)
    }
}

fn checkpoint(state: &mut egui::text_edit::TextEditState, selection: CCursorRange, text: &str) {
    let mut history = state.undoer();
    history.add_undo(&(selection, text.to_owned()));
    state.set_undoer(history);
}
