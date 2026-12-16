use super::section;
use dutchy_markdown_editor::MarkdownEditor;
use egui::Ui;

pub struct MarkdownEditorState {
    editor: MarkdownEditor,
    pub source: String,
    last_link: Option<String>,
}

impl Default for MarkdownEditorState {
    fn default() -> Self {
        Self {
            editor: MarkdownEditor::new("showcase-notebook"),
            source: SAMPLE.into(),
            last_link: None,
        }
    }
}

const SAMPLE: &str = "# Review notes\n\nCheck the **transcript** against [the interview](notes://interview).\n\n- [x] Import audio\n- [ ] Verify names\n\n```rust\nlet local = true;\n```";

pub fn show(ui: &mut Ui, state: &mut MarkdownEditorState) {
    section(ui, "01", "Working copy", |ui| {
        ui.label("Edit a block and choose Done to render it. Use Edit source to change several blocks together.");
        ui.label("Changes stay in memory while you browse the Showcase.");
        let result = state.editor.show(ui, &mut state.source);
        if let Some(link) = result.links.into_iter().next() {
            state.last_link = Some(link.href);
        }
    });
    section(ui, "02", "Host state", |ui| {
        let status = if state.source == SAMPLE {
            "Original"
        } else {
            "Modified"
        };
        ui.label(format!(
            "{status} · {} characters",
            state.source.chars().count()
        ));
        if let Some(link) = &state.last_link {
            ui.label(format!("Reported link (not opened) · {link}"));
        }
        if ui.button("Reset sample").clicked() {
            state.source = SAMPLE.into();
            state.last_link = None;
        }
    });
}
