//! Text fields keep one glyph and one caret stop for each character, also
//! where the font would draw a ligature (DS-157).

mod common;

use dutchy_egui::{
    DatePicker, Input, NumberInput, Textarea, Theme, TimePicker,
    calendar::{Date, Time},
};
use egui_kittest::{Harness, kittest::Queryable};

#[derive(Default)]
struct State {
    line: String,
    secret: String,
    notes: String,
    amount: f64,
    date: Option<Date>,
    time: Option<Time>,
}

fn fields(ui: &mut egui::Ui, state: &mut State) {
    ui.add(Input::new("line", &mut state.line).accessible_name("Line"));
    ui.add(
        Input::new("secret", &mut state.secret)
            .password(true)
            .accessible_name("Secret"),
    );
    ui.add(Textarea::new("notes", &mut state.notes).accessible_name("Notes"));
    ui.add(NumberInput::new("amount", &mut state.amount).accessible_name("Amount"));
    ui.add(DatePicker::new("date", &mut state.date).accessible_name("Date"));
    ui.add(TimePicker::new("time", &mut state.time).accessible_name("Time"));
}

fn harness(scale: f32) -> Harness<'static, State> {
    Harness::builder()
        .with_size([480.0, 640.0])
        .with_pixels_per_point(scale)
        .with_theme(egui::Theme::Light)
        .with_context_setup(|ctx| common::install(ctx, Theme::default().with_reduced_motion(true)))
        .build_ui_state(
            fields,
            State {
                line: "a->b <-- c".into(),
                secret: "a->b".into(),
                notes: "x -> y\nz --> w ".into(),
                ..Default::default()
            },
        )
}

/// The painted field text that equals `text`.
fn painted<'a>(h: &'a Harness<'_, State>, text: &str) -> &'a egui::Galley {
    common::galleys(&h.output().shapes)
        .into_iter()
        .find(|galley| galley.text() == text)
        .unwrap_or_else(|| panic!("{text:?} painted"))
}

/// Every drawn character has ink of its own, and no two share a caret stop.
fn assert_apart(galley: &egui::Galley) {
    for row in &galley.rows {
        let inked =
            |g: &egui::epaint::text::Glyph| g.chr.is_whitespace() || !g.uv_rect.is_nothing();
        assert!(row.glyphs.iter().all(inked), "{:?}", galley.text());
        let mut stops: Vec<f32> = row.glyphs.iter().map(|g| g.pos.x).collect();
        stops.push(row.size.x);
        assert!(stops.windows(2).all(|w| w[0] < w[1]), "{stops:?}");
    }
}

#[test]
fn inputs_and_text_areas_shape_ligatures_apart() {
    for scale in [1.0, 1.5, 2.0] {
        let mut h = harness(scale);
        h.run_steps(2);
        assert_apart(painted(&h, "a->b <-- c"));
        assert_apart(painted(&h, "x -> y\nz --> w "));
    }
}

#[test]
fn field_text_keeps_egui_layout_and_theme_colour() {
    let mut h = harness(1.0);
    h.run_steps(2);
    let foreground = Theme::default().palette.foreground;
    let line = painted(&h, "a->b <-- c");
    assert!(line.job.sections.len() > 1, "split where the font joined");
    assert!(
        line.job
            .sections
            .iter()
            .all(|s| s.format.color == foreground)
    );
    assert!(
        line.job
            .sections
            .iter()
            .all(|s| s.format.line_height.is_some())
    );
    assert_eq!(line.rows.len(), 1);
    let notes = painted(&h, "x -> y\nz --> w ");
    assert_eq!(notes.rows.len(), 2);
    // A trailing space keeps its width, so the caret moves as it is typed.
    assert!(notes.job.keep_trailing_whitespace);
    let last = notes.rows[1].glyphs.last().expect("a trailing space");
    assert!(last.chr == ' ' && last.advance_width > 0.0);
}

#[test]
fn a_password_stays_masked() {
    let mut h = harness(1.0);
    h.run_steps(2);
    let texts: Vec<&str> = common::galleys(&h.output().shapes)
        .into_iter()
        .map(|galley| galley.text())
        .collect();
    assert!(texts.contains(&"••••"), "{texts:?}");
    assert!(!texts.contains(&"a->b"), "{texts:?}");
}

#[test]
fn number_date_and_time_drafts_shape_ligatures_apart() {
    for name in ["Amount", "Date", "Time"] {
        let mut h = harness(1.0);
        h.run_steps(2);
        h.get_by_label(name).click();
        h.run_steps(2);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        h.run_steps(2);
        h.get_by_label(name).type_text("1->2");
        h.run_steps(2);
        assert_apart(painted(&h, "1->2"));
    }
}

#[test]
fn unicode_arrows_keep_separate_caret_stops_in_fields() {
    for scale in [1.0, 1.5, 2.0] {
        let mut h = harness(scale);
        h.state_mut().line = "AV—>To".into();
        h.state_mut().notes = "a <— b\nAV—>To".into();
        h.run_steps(2);
        assert_apart(painted(&h, "AV—>To"));
        assert_apart(painted(&h, "a <— b\nAV—>To"));
    }
}

#[test]
fn selectable_text_and_code_expose_individual_glyphs() {
    use dutchy_egui::{Accent, CodeBlock, Mode, Text};
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut editor = dutchy_markdown_editor::MarkdownEditor::new("editor");
        let mut source = String::from("Editor AV—>To");
        let mut h = Harness::builder()
            .with_size([520.0, 640.0])
            .with_pixels_per_point(scale)
            .with_context_setup(move |ctx| common::install(ctx, Theme::new(Accent::Orange, mode)))
            .build_ui(move |ui| {
                ui.add(Text::new("Label AV—>To"));
                ui.add(Text::heading("Office").uppercase(false));
                ui.add(CodeBlock::new("ops", "a != b ***").wrap(true));
                editor.show(ui, &mut source);
                #[cfg(feature = "markdown")]
                dutchy_egui::Markdown::new("sample", "Markdown <— text").show(ui);
            });
        h.run();
        let galleys = common::galleys(&h.output().shapes);
        for text in [
            "Label AV—>To",
            "Editor AV—>To",
            "Office",
            "a != b ***",
            #[cfg(feature = "markdown")]
            "Markdown <— text",
        ] {
            let g = galleys
                .iter()
                .find(|g| g.text() == text)
                .unwrap_or_else(|| panic!("missing {text}"));
            assert_apart(g);
        }
    }
}

#[test]
fn keyboard_selects_only_the_dash_in_a_mixed_arrow() {
    use egui::{Event, Key, Modifiers, OutputCommand};
    let mut h = harness(1.5);
    h.state_mut().line = "AV—>To".into();
    h.run_steps(2);
    h.get_by_label("Line").focus();
    h.run_steps(2);
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.key_press(Key::ArrowLeft);
    h.key_press(Key::ArrowRight);
    h.key_press(Key::ArrowRight);
    h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
    h.run();
    let g = painted(&h, "AV—>To");
    let row = &g.rows[0];
    let color = Theme::default().palette;
    let ink = |i: usize| row.visuals.mesh.vertices[row.glyphs[i].first_vertex as usize].color;
    assert_ne!(ink(2), ink(3));
    assert_eq!(ink(3), color.foreground);
    h.event(Event::Copy);
    h.run_steps(1);
    assert!(
        h.output()
            .platform_output
            .commands
            .iter()
            .any(|c| matches!(c, OutputCommand::CopyText(t) if t=="—"))
    );
}
