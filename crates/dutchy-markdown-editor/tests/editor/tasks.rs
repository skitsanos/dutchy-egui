use super::*;

/// Press and release on separate frames, as a real pointer does.
fn click_box(h: &mut Harness<'_, Note>, label: &str) {
    let pos = h
        .get_by_role_and_label(Role::CheckBox, label)
        .rect()
        .center();
    h.hover_at(pos);
    h.run_steps(2);
    for pressed in [true, false] {
        h.event(Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        h.run_steps(2);
    }
    h.run();
}

#[test]
fn pointer_toggle_keeps_the_caret_out_of_the_hidden_marker() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = note("- [ ] Ferry\n  - [ ] Café\n\nNotes", mode, scale);
        focus(&mut h);
        command(&mut h, Key::A);
        h.key_press(Key::ArrowRight);
        h.run();
        click_box(&mut h, "Café");
        h.event(Event::Text("!".into()));
        h.run();
        assert_eq!(h.state().text, "- [ ] Ferry\n  - [x] Café\n\nNotes!");
        click_box(&mut h, "Ferry");
        h.key_press(Key::Backspace);
        h.run();
        assert_eq!(h.state().text, "- [x] Ferry\n  - [x] Café\n\nNotes");
        h.check_accessibility();
    }
}

#[test]
fn pointer_toggle_preserves_a_selection() {
    let mut h = pick("- [ ] Ferry\n\nNotes here", "Notes");
    click_box(&mut h, "Ferry");
    h.event(Event::Text("Logs".into()));
    h.run();
    assert_eq!(h.state().text, "- [x] Ferry\n\nLogs here");
}

#[test]
fn pointer_toggle_does_not_focus_an_idle_editor() {
    let mut h = note("- [ ] Ferry\n\nNotes", Mode::Light, 1.0);
    click_box(&mut h, "Ferry");
    assert_eq!(h.state().text, "- [x] Ferry\n\nNotes");
    assert!(
        !h.get_by_role_and_label(Role::MultilineTextInput, "Markdown")
            .is_focused()
    );
    h.event(Event::Text("!".into()));
    h.run();
    assert_eq!(h.state().text, "- [x] Ferry\n\nNotes");
    assert_eq!(h.state().changes, 1);
}
