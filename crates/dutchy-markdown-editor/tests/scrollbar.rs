//! Exercise the scroll range exposed to the host, including the transition
//! from the first screen to an indexed note.
use dutchy_egui::{Accent, Mode, Theme, egui};
use dutchy_markdown_editor::MarkdownEditor;

fn mixed() -> String {
    (0..420)
        .map(|i| {
            format!(
                "## Stop {i}\n\nShort.\n\n{}\n\n- [ ] Check the compass\n\n",
                "Café by the canal, a **long crossing** in the morning. ".repeat(1 + i % 6)
            )
        })
        .collect()
}

#[test]
fn refining_estimates_preserves_the_scroll_range() {
    for (mode, scale, width) in [(Mode::Light, 1., 650.), (Mode::Dark, 1.5, 320.)] {
        let ctx = egui::Context::default();
        dutchy_egui::install(&ctx, Theme::new(Accent::Orange, mode));
        ctx.set_pixels_per_point(scale);
        let mut editor = MarkdownEditor::new("scroll");
        let mut text = mixed();
        let mut frame = |y: f32| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, 540.),
                )),
                ..Default::default()
            };
            let mut size = 0.;
            let mut out = ctx.run_ui(input, |ui| {
                let result = egui::ScrollArea::vertical()
                    .animated(false)
                    .vertical_scroll_offset(y)
                    .show(ui, |ui| {
                        editor.show(ui, &mut text);
                    });
                size = result.content_size.y;
                assert!((result.state.clamped_offset().y - y).abs() <= 1.);
            });
            out.textures_delta.clear();
            let field = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text().contains("Stop 0") => Some(t),
                    _ => None,
                })
                .unwrap();
            let rows: Vec<_> = field
                .galley
                .rows
                .iter()
                .filter(|r| {
                    (0.0..540.).contains(&(field.pos.y + r.pos.y)) && !r.text().trim().is_empty()
                })
                .map(|r| {
                    assert!(!r.visuals.mesh.vertices.is_empty());
                    (r.text(), (field.pos.y + r.pos.y).round() as i32)
                })
                .collect();
            assert!(!rows.is_empty());
            (size, rows)
        };
        frame(0.); // Settle the pixel scale before comparing the same width.
        let (open, top) = frame(0.);
        ctx.memory_mut(|m| m.request_focus(egui::Id::unique("scroll").with("document")));
        let (indexed, focused) = frame(0.);
        assert!((open - indexed).abs() <= 1.);
        assert_eq!(top, focused);
        let middle = (indexed - 540.) * 0.38;
        let (_, previous) = frame(middle);
        for f in [0.39, 0.42, 0.56, 0.72, 0.85, 0.94, 0.63, 0.4] {
            let (height, _) = frame(f * (indexed - 540.));
            assert!(
                (height - indexed).abs() <= 1.,
                "{width}: {indexed} -> {height}"
            );
        }
        assert_eq!(frame(middle).1, previous);
        let (_, returned) = frame(0.);
        // Focus reveals the heading marker without moving the text rows.
        assert_eq!(returned[0].1, top[0].1);
        assert_eq!(returned[1..], top[1..]);
    }
}
