//! Interaction tests for the Markdown editor, driven through egui_kittest.
use dutchy_egui::{Accent, Mode, Theme, egui};
use dutchy_markdown_editor::MarkdownEditor;
use egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};

#[derive(Default)]
struct Note {
    text: String,
    changes: usize,
    links: Vec<String>,
}

fn note(source: &str, mode: Mode, scale: f32) -> Harness<'static, Note> {
    let mut editor = MarkdownEditor::new("note");
    let mut h = Harness::builder()
        .with_size([320.0, 620.0])
        .with_pixels_per_point(scale)
        .with_context_setup(move |ctx| dutchy_egui::install(ctx, Theme::new(Accent::Orange, mode)))
        .build_ui_state(
            move |ui, state: &mut Note| {
                let result = editor.show(ui, &mut state.text);
                state.changes += usize::from(result.changed);
                state.links.extend(result.links.into_iter().map(|l| l.href));
            },
            Note {
                text: source.into(),
                ..Default::default()
            },
        );
    h.run();
    h
}

fn command(h: &mut Harness<'_, Note>, key: Key) {
    for pressed in [true, false] {
        h.event(Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        });
        h.run_steps(2);
    }
}

fn focus(h: &mut Harness<'_, Note>) {
    h.get_by_role_and_label(Role::MultilineTextInput, "Markdown")
        .focus();
    h.run();
}

#[test]
fn continuous_selection_replacement_and_undo() {
    let original = "# Title\n\n**Café**\n\nSfârșit";
    for mode in [Mode::Light, Mode::Dark] {
        for scale in [1.0, 2.0] {
            let mut h = note(original, mode, scale);
            assert!(h.query_by_label("Edit block 1").is_none());
            focus(&mut h);
            assert_eq!(h.state().changes, 0);
            command(&mut h, Key::A);
            h.event(Event::Text("Început".into()));
            h.run();
            assert_eq!(h.state().text, "Început");
            assert_eq!(h.state().changes, 1);
            command(&mut h, Key::Z);
            assert_eq!(h.state().text, original);
            h.check_accessibility();
        }
    }
}

#[test]
fn formatting_and_view_switch_preserve_unicode_selection() {
    let mut h = note("Café λ", Mode::Light, 1.0);
    focus(&mut h);
    command(&mut h, Key::A);
    command(&mut h, Key::B);
    assert_eq!(h.state().text, "**Café λ**");
    h.get_by_label("Edit source").click();
    h.run();
    h.get_by_label("Live view").click();
    h.run();
    h.get_by_label("Bold").click();
    h.run();
    assert_eq!(h.state().text, "Café λ");
    assert_eq!(h.state().changes, 2);
}

#[test]
fn sample_renders_without_mutation() {
    let source = include_str!("../examples/sample.md");
    let h = note(source, Mode::Light, 1.0);
    assert_eq!(h.state().text, source);
    assert_eq!(h.state().changes, 0);
    assert!(h.state().links.is_empty());
}

#[test]
fn link_request_uses_document_references_without_opening_them() {
    let source = "[Field notes][note]\n\n[note]: notes://field";
    let mut h = note(source, Mode::Light, 1.0);
    focus(&mut h);
    h.key_press(Key::ArrowRight);
    h.run();
    command(&mut h, Key::Enter);
    assert_eq!(h.state().links, ["notes://field"]);
    assert_eq!(h.state().text, source);
    assert_eq!(h.state().changes, 0);
}

#[test]
fn replacing_host_document_discards_old_undo_and_selection() {
    let mut h = note("Old", Mode::Dark, 1.5);
    focus(&mut h);
    command(&mut h, Key::A);
    h.event(Event::Text("edited".into()));
    h.run();
    h.state_mut().text = "New".into();
    h.run();
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, "New");
    assert_eq!(h.state().changes, 1);
}

#[test]
fn empty_note_takes_text_and_undo_after_a_view_change() {
    let mut h = note("", Mode::Light, 1.5);
    focus(&mut h);
    h.event(Event::Text("**One**\n\nTwo".into()));
    h.run();
    assert_eq!(h.state().text, "**One**\n\nTwo");
    h.get_by_label("Edit source").click();
    h.run();
    assert!(
        h.get_by_role_and_label(Role::MultilineTextInput, "Markdown")
            .is_focused()
    );
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, "");
}

/// Focus the note and select the first occurrence of `span`.
fn pick(source: &str, span: &str) -> Harness<'static, Note> {
    let mut h = note(source, Mode::Light, 1.0);
    focus(&mut h);
    command(&mut h, Key::A);
    h.key_press(Key::ArrowLeft);
    for _ in source[..source.find(span).unwrap()].chars() {
        h.key_press(Key::ArrowRight);
    }
    for _ in span.chars() {
        h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
    }
    h.run();
    h
}

fn at(h: &Harness<'_, Note>, index: usize) -> egui::Pos2 {
    let shape = h
        .output()
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text().contains("crossing") => Some(t),
            _ => None,
        })
        .unwrap();
    let cursor = shape
        .galley
        .pos_from_cursor(egui::text::CCursor::new(index));
    shape.pos + cursor.center().to_vec2()
}

#[test]
fn drag_across_paragraphs_preserves_the_unselected_markdown() {
    let mut h = note("**Été** first\n\ncrossing last", Mode::Dark, 1.5);
    let start = at(&h, "**Été** ".chars().count());
    let end = at(&h, "**Été** first\n\ncrossing".chars().count());
    h.hover_at(start);
    h.run_steps(2);
    h.drag_at(start);
    h.run_steps(2);
    h.hover_at(end);
    h.run_steps(2);
    h.drop_at(end);
    h.run_steps(2);
    h.event(Event::Text("next".into()));
    h.run();
    assert_eq!(h.state().text, "**Été** next last");
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, "**Été** first\n\ncrossing last");
}

#[test]
fn modified_click_reports_a_link_once() {
    let mut h = note("A [crossing](notes://ferry).", Mode::Light, 1.0);
    let pos = at(&h, 6);
    h.hover_at(pos);
    h.run_steps(2);
    h.event(Event::ModifiersChanged(Modifiers::COMMAND));
    for pressed in [true, false] {
        h.event(Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::COMMAND,
        });
        h.run_steps(2);
    }
    assert_eq!(h.state().links, ["notes://ferry"]);
    assert_eq!(h.state().changes, 0);
}

#[path = "editor/formatting.rs"]
mod formatting;
#[path = "editor/lists.rs"]
mod lists;
#[path = "editor/tasks.rs"]
mod tasks;
