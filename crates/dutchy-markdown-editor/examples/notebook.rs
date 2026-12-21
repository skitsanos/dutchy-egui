//! A sandbox window for trying the Markdown editor with real input.
use dutchy_egui::{Theme, egui};
use dutchy_markdown_editor::MarkdownEditor;

struct Notebook {
    editor: MarkdownEditor,
    text: String,
    status: String,
}
impl eframe::App for Notebook {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Dutchy  /  Markdown lab");
            ui.label(&self.status);
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
                let result = self.editor.show(ui, &mut self.text);
                if result.changed {
                    self.status =
                        format!("{} characters · in memory only", self.text.chars().count());
                }
                if let Some(link) = result.links.first() {
                    self.status = format!("Link requested · {}", link.href);
                }
            });
        });
    }
}
fn main() -> eframe::Result {
    eframe::run_native(
        "Markdown lab",
        eframe::NativeOptions::default(),
        Box::new(|cc| {
            dutchy_egui::install(&cc.egui_ctx, Theme::default());
            Ok(Box::new(Notebook {
                editor: MarkdownEditor::new("sample"),
                text: include_str!("sample.md").into(),
                status: "Sandbox · closing the window discards edits".into(),
            }))
        }),
    )
}
