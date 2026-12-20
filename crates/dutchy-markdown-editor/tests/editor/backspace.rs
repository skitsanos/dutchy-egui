use super::*;

#[test]
fn top_level_removes_the_whole_prefix_and_keeps_the_caret() {
    for marker in ["- ", "* ", "+ ", "- [X] ", "9) [ ] ", "10. "] {
        let source = format!("Café\r\n\r\n{marker}λ");
        let mut h = before(&source, "λ");
        press(&mut h, Key::Backspace);
        assert_eq!(h.state().text, "Café\r\n\r\nλ");
        assert_eq!(h.state().changes, 1);
        h.event(Event::Text("a".into()));
        h.run();
        assert_eq!(h.state().text, "Café\r\n\r\naλ");
    }
}

#[test]
fn backspace_promotes_one_level_per_press_and_renumbers() {
    let source = "1. A\n   1. B\n      1. C\n   2. D\n2. E";
    let mut h = before(source, "C\n   2. D\n2. E");
    for expected in [
        "1. A\n   1. B\n   2. C\n   3. D\n2. E",
        "1. A\n   1. B\n2. C\n   1. D\n3. E",
        "1. A\n   1. B\nC\n   2. D\n2. E",
    ] {
        press(&mut h, Key::Backspace);
        assert_eq!(h.state().text, expected);
    }
    for _ in 0..3 {
        command(&mut h, Key::Z);
    }
    assert_eq!(h.state().text, source);
}

#[test]
fn marker_removal_closes_numbering_gaps() {
    for (suffix, expected) in [
        ("A\n2. B\n3. C", "A\n1. B\n2. C"),
        ("B\n3. C", "1. A\nB\n2. C"),
    ] {
        let mut h = before("1. A\n2. B\n3. C", suffix);
        press(&mut h, Key::Backspace);
        assert_eq!(h.state().text, expected);
    }
}

#[test]
fn promoted_parent_carries_its_children_across_ten() {
    let mut h = before(
        "9) A\n\n   1) B\n      - [x] Child\n10) C",
        "B\n      - [x] Child\n10) C",
    );
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().text, "9) A\n\n10) B\n    - [x] Child\n11) C");
}

#[test]
fn empty_task_promotes_then_exits() {
    let mut h = end("- A\n  - [ ] ");
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().text, "- A\n- [ ] ");
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().text, "- A\n");
}

#[test]
fn nested_checked_task_stays_checked_until_its_marker_is_removed() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = note("- A\n  - B\n    - [x] λ", mode, scale);
        focus(&mut h);
        command(&mut h, Key::A);
        press(&mut h, Key::ArrowRight);
        press(&mut h, Key::ArrowLeft);
        let x = |h: &Harness<'_, Note>| h.get_by_role_and_label(Role::CheckBox, "λ").rect().left();
        let initial = x(&h);
        press(&mut h, Key::Backspace);
        assert_eq!(h.state().text, "- A\n  - B\n  - [x] λ");
        let middle = x(&h);
        assert!(middle < initial);
        press(&mut h, Key::Backspace);
        assert_eq!(h.state().text, "- A\n  - B\n- [x] λ");
        assert!(x(&h) < middle);
        press(&mut h, Key::Backspace);
        assert_eq!(h.state().text, "- A\n  - B\nλ");
        assert!(h.query_by_role(Role::CheckBox).is_none());
        h.check_accessibility();
    }
}

#[test]
fn native_deletion_in_source_code_selections_and_text() {
    let mut h = before("- word", "word");
    h.get_by_label("Edit source").click();
    h.run();
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().text, "-word");
    let mut h = before("```\n1. Text\n```", "Text\n```");
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().text, "```\n1.Text\n```");
    let mut h = before("- word", "word");
    h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
    h.run();
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().text, "- ord");
    h.event(Event::Text("x".into()));
    h.key_press(Key::Backspace);
    h.run();
    assert_eq!(h.state().text, "- ord");
    press(&mut h, Key::ArrowRight);
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().text, "- rd");
}

#[test]
fn promote_first_numbered_child_restarts_remaining_siblings() {
    let mut h = before(
        "1. A\n   1. B\n   2. C\n   3. D\n2. E",
        "B\n   2. C\n   3. D\n2. E",
    );
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().text, "1. A\n2. B\n   1. C\n   2. D\n3. E");
}
