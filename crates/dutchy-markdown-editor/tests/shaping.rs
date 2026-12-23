//! Editor text keeps one glyph and one caret stop for each character, also
//! where the font would draw a ligature (DS-167).

#[path = "../../../tests/common/galleys.rs"]
mod galleys;

use dutchy_egui::{Accent, Mode, Theme};
use dutchy_markdown_editor::MarkdownEditor;
use egui_kittest::Harness;

#[test]
fn editor_text_exposes_individual_glyphs() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut editor = MarkdownEditor::new("editor");
        let mut source = String::from("Editor AV—>To");
        let mut h = Harness::builder()
            .with_size([520.0, 640.0])
            .with_pixels_per_point(scale)
            .with_context_setup(move |ctx| {
                dutchy_egui::install(ctx, Theme::new(Accent::Orange, mode));
            })
            .build_ui(move |ui| {
                editor.show(ui, &mut source);
            });
        h.run();
        let galleys = galleys::galleys(&h.output().shapes);
        let text = galleys
            .iter()
            .find(|galley| galley.text() == "Editor AV—>To")
            .expect("painted editor text");
        for row in &text.rows {
            assert!(
                row.glyphs
                    .iter()
                    .all(|g| g.chr.is_whitespace() || !g.uv_rect.is_nothing())
            );
            let mut stops: Vec<f32> = row.glyphs.iter().map(|g| g.pos.x).collect();
            stops.push(row.size.x);
            assert!(stops.windows(2).all(|w| w[0] < w[1]), "{stops:?}");
        }
    }
}
