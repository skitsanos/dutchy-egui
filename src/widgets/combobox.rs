use crate::{
    Input, MenuItem,
    commands::dispatch::ime_active,
    tokens::{border, menu as geometry},
    widgets::search::{
        Cursor, Results, SearchKeys, Selection, any_match, input_metadata, options_popup,
    },
};
use egui::text::{CCursor, CCursorRange};
use egui::{Event, Id, IdSalt, Key, Modifiers, Response, TextEdit, Ui, UiBuilder};
use std::{borrow::Cow, collections::HashSet};

/// Native input, popup geometry and explicit commit feedback.
#[non_exhaustive]
pub struct ComboboxResponse {
    /// Editor response; changed covers typing and an accepted suggestion.
    pub response: Response,
    /// Enter was pressed or a suggestion was chosen. The text is final for now.
    pub committed: bool,
    /// Index of the suggestion the commit came from; None for text as typed.
    pub suggestion: Option<usize>,
    /// Visible popup geometry, if shown.
    pub popup: Option<Response>,
}

/// Free-text editor with ranked suggestions. The host owns the text; a
/// suggestion only ever replaces it when the user picks one.
#[must_use = "Call show to render the combobox"]
pub struct Combobox<'a, S> {
    id: IdSalt,
    text: &'a mut String,
    suggestions: &'a [S],
    name: Cow<'a, str>,
    placeholder: Cow<'a, str>,
    enabled: bool,
}

impl<'a, S: AsRef<str>> Combobox<'a, S> {
    /// Bind stable identity, the host's text and its suggestions. Repeated
    /// suggestions are listed once.
    pub fn new(id: impl egui::AsIdSalt, text: &'a mut String, suggestions: &'a [S]) -> Self {
        Self {
            id: IdSalt::new(id),
            text,
            suggestions,
            name: Cow::Borrowed("Text with suggestions"),
            placeholder: Cow::Borrowed(""),
            enabled: true,
        }
    }
    /// Input accessibility name; Field can also supply its visible label.
    pub fn accessible_name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = name.into();
        self
    }
    /// Empty-text hint.
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
    /// Disable editing and suggestions, closing the popup.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    /// Typing ranks the suggestions without picking one. Up/Down/Home/End move
    /// to a suggestion and Enter accepts it; Enter with none picked commits the
    /// text as typed. Escape and Tab close the suggestions and keep the text.
    pub fn show(self, ui: &mut Ui) -> ComboboxResponse {
        let root = ui.make_persistent_id(("dutchy-combobox", self.id));
        ui.scope_builder(UiBuilder::new().scope_id(root), |ui| {
            if !self.enabled {
                ui.disable();
            }
            self.render(ui, root)
        })
        .inner
    }

    fn render(self, ui: &mut Ui, root: Id) -> ComboboxResponse {
        let items = self.items();
        let mut cursor = Cursor::load(ui.ctx(), root);
        cursor.manual = true;
        let mut open = cursor.was_open;
        let input_id = ui.make_persistent_id(IdSalt::new("text"));
        let (keys, enter) = entry_keys(ui, input_id, open);
        let mut response = ui.add(
            Input::new("text", self.text)
                .accessible_name(self.name.as_ref())
                .placeholder(self.placeholder.as_ref())
                .without_return_key(),
        );
        if response.clicked() || response.changed() || keys.opens() {
            open = true;
        }
        // Free text is valid, so an empty list hides instead of reporting no matches.
        let closes = !ui.is_enabled() || keys.escape || keys.tab;
        if closes || !any_match(&items, self.text) {
            open = false;
        }
        let exact = items
            .iter()
            .find(|item| item.label == self.text.as_str())
            .map(|item| item.id);
        let shown = options_popup(
            &response,
            root,
            &mut open,
            Results {
                items: &items,
                query: self.text,
                name: &format!("{} suggestions", self.name),
                selection: Selection::Single(exact),
                height: geometry::RESULTS_HEIGHT
                    .min((ui.ctx().content_rect().height() - border::STANDARD * 2.0).max(0.0)),
            },
            &mut cursor,
            &keys,
        );
        let (popup, list, active, suggestion) = match shown {
            Some(shown) => (
                Some(shown.response),
                Some(shown.inner.response.id),
                shown.inner.active,
                shown.inner.action,
            ),
            None => (None, None, None, None),
        };
        if let Some(index) = suggestion {
            self.text.clear();
            self.text.push_str(self.suggestions[index].as_ref());
            caret_to_end(ui, response.id, self.text);
            response.mark_changed();
        }
        let committed = suggestion.is_some() || enter;
        if committed {
            open = false;
            ui.ctx().request_repaint();
        }
        if suggestion.is_some() || keys.escape {
            response.request_focus();
        }
        input_metadata(&response, open, list, active);
        cursor.was_open = open;
        cursor.store(ui.ctx(), root);
        ComboboxResponse {
            response,
            committed,
            suggestion,
            popup,
        }
    }

    /// One result row per distinct suggestion, valued by its index.
    fn items(&self) -> Vec<MenuItem<'a, usize>> {
        let mut seen = HashSet::new();
        let mut items = Vec::new();
        for (index, suggestion) in self.suggestions.iter().enumerate() {
            let label: &'a str = suggestion.as_ref();
            if seen.insert(label) {
                items.push(MenuItem::new(index, label));
            }
        }
        items
    }
}

/// Search keys plus a fresh, unmodified Enter. The editor has no return key of
/// its own, and a held Enter or an IME confirmation must not commit.
fn entry_keys(ui: &Ui, input: Id, open: bool) -> (SearchKeys, bool) {
    if !ui.is_enabled() || ime_active(ui.ctx()) {
        return (SearchKeys::default(), false);
    }
    let focused = ui.memory(|memory| memory.has_focus(input));
    let enter = focused
        && ui.input(|input| {
            input.events.iter().any(|event| {
                matches!(event,
                    Event::Key { key: Key::Enter, pressed: true, repeat: false, modifiers, .. }
                    if modifiers.is_none()
                )
            })
        });
    let mut keys = SearchKeys::take(ui, input, open);
    keys.activate &= enter;
    if focused {
        ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter));
    }
    (keys, enter)
}

fn caret_to_end(ui: &Ui, editor: Id, text: &str) {
    let mut state = TextEdit::load_state(ui.ctx(), editor).unwrap_or_default();
    let end = CCursor::new(text.chars().count());
    state.cursor.set_char_range(Some(CCursorRange::one(end)));
    state.store(ui.ctx(), editor);
}
