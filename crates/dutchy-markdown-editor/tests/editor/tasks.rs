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
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, "- [x] Ferry\n\nNotes here");
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, "- [ ] Ferry\n\nNotes here");
    command(&mut h, Key::Y);
    h.event(Event::Text("Plans".into()));
    h.run();
    assert_eq!(h.state().text, "- [x] Ferry\n\nPlans here");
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

#[test]
fn consecutive_toggles_and_immediate_typing_undo_and_redo_independently() {
    let original = "Notes\n\n- [ ] Ferry\n  - [ ] Café";
    let checked = "Notes\n\n- [ ] Ferry\n  - [x] Café";
    for (focused, mode, scale) in [(false, Mode::Light, 1.0), (true, Mode::Dark, 2.0)] {
        let mut h = note(original, mode, scale);
        if focused {
            focus(&mut h);
        }
        click_box(&mut h, "Café");
        assert_eq!(h.state().text, checked);
        click_box(&mut h, "Café");
        assert_eq!(h.state().text, original);
        if !focused {
            focus(&mut h);
        }
        h.event(Event::Text("!".into()));
        h.run();
        let typed = format!("!{original}");
        assert_eq!(h.state().text, typed);
        for expected in [original, checked, original] {
            command(&mut h, Key::Z);
            assert_eq!(h.state().text, expected, "focused={focused}");
        }
        for expected in [checked, original, &typed] {
            command(&mut h, Key::Y);
            assert_eq!(h.state().text, expected, "focused={focused}");
        }
        assert_eq!(h.state().changes, 9);
    }
}

#[test]
fn toggle_after_undo_discards_the_old_redo_branch() {
    let mut h = note("Notes\n\n- [ ] Ferry", Mode::Light, 1.0);
    focus(&mut h);
    h.event(Event::Text("!".into()));
    h.run();
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, "Notes\n\n- [ ] Ferry");
    click_box(&mut h, "Ferry");
    command(&mut h, Key::Y);
    assert_eq!(h.state().text, "Notes\n\n- [x] Ferry");
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, "Notes\n\n- [ ] Ferry");
    command(&mut h, Key::Y);
    assert_eq!(h.state().text, "Notes\n\n- [x] Ferry");
}

#[test]
fn distant_tasks_keep_tab_order_and_accessible_text_after_word_edit() {
    let prose = "plain text ".repeat(3300);
    let source = format!("Café\n\n{prose}\n\n- [ ] North\n- [ ] South\n\n{prose}\n\nEnd");
    let mut h = note(&source, Mode::Dark, 1.5);
    focus(&mut h);
    h.key_press(Key::ArrowRight);
    h.run();
    h.event(Event::Text("λ".into()));
    h.run();
    assert!(h.state().text.starts_with("Cλafé"));
    assert!(
        h.get_by_role_and_label(Role::MultilineTextInput, "Markdown")
            .value()
            .unwrap()
            .ends_with("End")
    );
    assert!(h.query_by_role_and_label(Role::CheckBox, "North").is_some());
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, source);
    for label in ["North", "South"] {
        h.key_press(Key::Tab);
        h.run();
        assert!(h.get_by_role_and_label(Role::CheckBox, label).is_focused());
    }
    h.check_accessibility();
}

const ROUTE: &str = "1. Check the route\n   - [ ] Bell\n2. Save";

fn route(mode: Mode, scale: f32, reverse: bool) -> Harness<'static, Note> {
    let mut h = note(ROUTE, mode, scale);
    focus(&mut h);
    command(&mut h, Key::A);
    if reverse {
        h.key_press(Key::ArrowRight);
        for _ in 0..2 {
            h.key_press(Key::ArrowLeft);
        }
    } else {
        h.key_press(Key::ArrowLeft);
        for _ in 0..5 {
            h.key_press(Key::ArrowRight);
        }
    }
    h.run();
    h
}

#[test]
fn vertical_navigation_lands_on_the_task_label() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        for reverse in [true, false] {
            let mut h = route(mode, scale, reverse);
            h.key_press(if reverse {
                Key::ArrowUp
            } else {
                Key::ArrowDown
            });
            h.run();
            h.key_press(Key::Enter);
            h.run();
            assert_eq!(h.state().text, ROUTE.replace("Bell", "\n   - [ ] Bell"));
            command(&mut h, Key::Z);
            assert_eq!(h.state().text, ROUTE);
            h.event(Event::Text("é".into()));
            h.run();
            assert_eq!(h.state().text, ROUTE.replace("Bell", "éBell"));
        }
    }
}

#[test]
fn selected_task_has_no_marker_ink_after_undo() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        for reverse in [true, false] {
            let mut h = route(mode, scale, reverse);
            for _ in 0..2 {
                h.key_press_modifiers(
                    Modifiers::SHIFT,
                    if reverse {
                        Key::ArrowUp
                    } else {
                        Key::ArrowDown
                    },
                );
                h.run();
            }
            h.key_press(Key::Enter);
            h.run();
            assert_eq!(h.state().text, "1. ");
            command(&mut h, Key::Z);
            assert_eq!(h.state().text, ROUTE);
            let shape = h
                .output()
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text().contains("Bell") => Some(t),
                    _ => None,
                })
                .unwrap();
            let checkbox = h.get_by_role_and_label(Role::CheckBox, "Bell").rect();
            let label = shape
                .galley
                .pos_from_cursor(egui::text::CCursor::new(ROUTE.find("Bell").unwrap()));
            assert!(shape.pos.x + label.left() >= checkbox.right());
            assert!(!shape.galley.text().contains(']'));
            h.check_accessibility();
        }
    }
}

#[test]
fn checked_task_syntax_is_visible_only_in_source_view() {
    let source = "1. Café\n   - [X] Bell\n2. Save";
    let mut h = note(source, Mode::Dark, 1.5);
    focus(&mut h);
    let projected = |h: &Harness<'_, Note>| {
        h.output()
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text().contains("Bell") => {
                    Some(t.galley.text().to_owned())
                }
                _ => None,
            })
            .unwrap()
    };
    command(&mut h, Key::A);
    let live = projected(&h);
    assert_eq!(live.chars().count(), source.chars().count());
    assert!(!live.contains(['[', 'X', ']']));
    h.get_by_label("Edit source").click();
    h.run();
    assert_eq!(projected(&h), source);
    assert!(h.query_by_role(Role::CheckBox).is_none());
    h.get_by_label("Live view").click();
    h.run();
    assert_eq!(projected(&h), live);
    assert_eq!(h.state().changes, 0);
    click_box(&mut h, "Bell");
    assert_eq!(h.state().text, source.replace("[X]", "[ ]"));
}
