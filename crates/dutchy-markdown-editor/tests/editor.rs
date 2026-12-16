use dutchy_egui::{Accent, Mode, Theme, egui};
use dutchy_markdown_editor::MarkdownEditor;
use egui_kittest::{Harness, kittest::Queryable};

#[test]
fn edit_then_toggle_preserves_neighbors() {
    for mode in [Mode::Light, Mode::Dark] {
        for scale in [1.0, 2.0] {
            let mut editor = MarkdownEditor::new("note");
            let mut h = Harness::builder()
                .with_size([320.0, 620.0])
                .with_pixels_per_point(scale)
                .with_context_setup(move |ctx| {
                    dutchy_egui::install(ctx, Theme::new(Accent::Orange, mode))
                })
                .build_ui_state(
                    move |ui, state: &mut (String, bool)| {
                        let result = editor.show(ui, &mut state.0);
                        state.1 |= result.changed;
                        assert!(result.links.is_empty());
                    },
                    ("# Title\n\nBody\n\nSfârșit".to_owned(), false),
                );
            h.run();
            let button = h.get_by_label("Edit block 2");
            assert!(button.rect().right() <= 320.0);
            button.click();
            h.run();
            assert!(!h.state().1);
            h.event(egui::Event::Text("é".into()));
            h.run();
            assert!(h.state().1);
            let edited = h.state().0.clone();
            assert!(
                edited.starts_with("# Title\n\n")
                    && edited.ends_with("\n\nSfârșit")
                    && edited.contains('é')
            );
            h.get_by_label("Done").click();
            h.run();
            h.get_by_label("Edit source").click();
            h.run();
            h.get_by_label("Live view").click();
            h.run();
            assert_eq!(h.state().0, edited);
        }
    }
}

#[test]
fn sample_renders_without_mutation() {
    let mut editor = MarkdownEditor::new("example");
    let mut h = Harness::builder()
        .with_size([760., 1600.])
        .with_context_setup(|ctx| dutchy_egui::install(ctx, Theme::default()))
        .build_ui_state(
            move |ui, text: &mut String| {
                assert!(!editor.show(ui, text).changed);
            },
            include_str!("../examples/sample.md").to_string(),
        );
    h.run();
    assert_eq!(h.state(), include_str!("../examples/sample.md"));
}
