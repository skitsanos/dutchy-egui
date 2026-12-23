use dutchy_egui::{
    Accordion, AccordionItem, AccordionState, Container, ContainerWidth, Markdown, Spacing,
    tokens::space,
};
use dutchy_markdown_editor::MarkdownEditor;
use egui::Ui;

pub struct MarkdownEditorState {
    editor: MarkdownEditor,
    pub source: String,
    last_link: Option<String>,
    shortcuts: AccordionState<()>,
}

impl Default for MarkdownEditorState {
    fn default() -> Self {
        Self {
            editor: MarkdownEditor::new("showcase-notebook"),
            source: SAMPLE.into(),
            last_link: None,
            shortcuts: AccordionState::Single(None),
        }
    }
}

const SHORTCUTS: &str = include_str!("../../../crates/dutchy-markdown-editor/SHORTCUTS.md");
const SAMPLE: &str = include_str!("../../../crates/dutchy-markdown-editor/examples/sample.md");

pub fn show(ui: &mut Ui, state: &mut MarkdownEditorState) {
    Container::new("writing-desk")
        .max_width(ContainerWidth::Xl2)
        .padding(Spacing::Sm)
        .show(ui, |ui| {
            let items = [AccordionItem::new((), "Keyboard shortcuts")];
            Accordion::new("editor-help", &mut state.shortcuts, &items)
                .accessible_name("Editor help")
                .show(ui, |ui, _| {
                    Markdown::new("editor-keys", SHORTCUTS)
                        .accessible_name("Editor shortcut reference")
                        .show(ui);
                });
            let result = state.editor.show(ui, &mut state.source);
            if let Some(link) = result.links.into_iter().next() {
                state.last_link = Some(link.href);
            }
            ui.add_space(space::LG);
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if ui.cursor().top() < ui.clip_rect().bottom()
                    || ui.ctx().has_accesskit_node(egui::accesskit_root_id())
                {
                    let words = state
                        .source
                        .split_whitespace()
                        .filter(|s| s.chars().any(char::is_alphanumeric))
                        .count();
                    ui.weak(format!(
                        "{words} words · {} characters",
                        state.source.chars().count()
                    ));
                    if state.source != SAMPLE {
                        ui.weak("Modified");
                    }
                }
                if ui.small_button("Reset sample").clicked() {
                    state.source = SAMPLE.into();
                    state.last_link = None;
                }
            });
            if let Some(link) = &state.last_link {
                ui.weak(format!("Link requested · {link}"));
            }
        });
}
