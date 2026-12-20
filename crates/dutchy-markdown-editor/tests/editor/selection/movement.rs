use super::*;

fn move_items(h: &mut Harness<'_, Note>, key: Key) {
    h.key_press_modifiers(Modifiers::ALT, key);
    h.run();
}

#[test]
fn moves_from_a_continuation_across_ten_with_children_and_caret() {
    let source = "8) A\r\n9) B\r\n   caféλ\r\n   1. kid\r\n      - leaf\r\n10) C\r\n    note";
    let moved = "8) A\r\n9) C\r\n   note\r\n10) B\r\n    caféλ\r\n    1. kid\r\n       - leaf";
    let mut h = before(source, &source[source.find('λ').unwrap()..]);
    move_items(&mut h, Key::ArrowDown);
    assert_eq!(h.state().text, moved);
    assert_eq!(h.state().changes, 1);
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, source);
    command(&mut h, Key::Y);
    assert_eq!(h.state().text, moved);
    h.event(Event::Text("!".into()));
    h.run();
    assert_eq!(h.state().text, moved.replace("λ", "!λ"));
}

#[test]
fn nested_siblings_move_as_one_and_keep_the_same_selection() {
    let source = "1. P\n   1. A\n      - stay\n   2. B\n      café\n      - kid\n   3. C\n      detail\n   4. D\n2. Q";
    let span = "fé\n      - kid\n   3. C";
    for reverse in [true, false] {
        let mut h = select(source, span, reverse);
        move_items(&mut h, Key::ArrowUp);
        assert_eq!(
            h.state().text,
            "1. P\n   1. B\n      café\n      - kid\n   2. C\n      detail\n   3. A\n      - stay\n   4. D\n2. Q"
        );
        move_items(&mut h, Key::ArrowDown);
        assert_eq!(h.state().text, source);
        move_items(&mut h, Key::ArrowDown);
        assert_eq!(
            h.state().text,
            "1. P\n   1. A\n      - stay\n   2. D\n   3. B\n      café\n      - kid\n   4. C\n      detail\n2. Q"
        );
        move_items(&mut h, Key::ArrowUp);
        assert_eq!(h.state().text, source);
        command(&mut h, Key::B);
        assert_eq!(h.state().text, source.replace(span, &format!("**{span}**")));
    }
}

#[test]
fn exclusive_endpoint_and_loose_spacing_survive_the_move() {
    let mut h = select("- A\n\n- B\n- C\n- D", "- B\n- C\n", true);
    move_items(&mut h, Key::ArrowDown);
    assert_eq!(h.state().text, "- A\n\n- D\n- B\n- C");
    move_items(&mut h, Key::ArrowUp);
    assert_eq!(h.state().text, "- A\n\n- B\n- C\n- D");
    let mut h = end("- A\n\n- B");
    move_items(&mut h, Key::ArrowUp);
    assert_eq!(h.state().text, "- B\n\n- A");
}

#[test]
fn boundaries_never_cross_parents_or_prose() {
    let source = "1. A\n   1. B\n   2. C\n2. D\n\nParagraph\n\n1. E";
    for (span, key) in [
        ("B", Key::ArrowUp),
        ("C", Key::ArrowDown),
        ("D", Key::ArrowDown),
        ("C\n2. D", Key::ArrowUp),
    ] {
        let mut h = select(source, span, true);
        move_items(&mut h, key);
        assert_eq!(h.state().text, source);
        assert_eq!(h.state().changes, 0);
        h.event(Event::Text("!".into()));
        h.run();
        assert_eq!(h.state().text, source.replace(span, "!"));
    }
}

#[test]
fn task_and_descendant_move_once_and_remain_clickable() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = note("- [x] A\n  detail\n  - [ ] Child\n- [ ] B", mode, scale);
        focus(&mut h);
        command(&mut h, Key::A);
        press(&mut h, Key::ArrowLeft);
        for _ in "- [x] A\n  detail\n  - [ ] Ch".chars() {
            h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
        }
        h.run();
        let rect = |h: &Harness<'_, Note>| h.get_by_role_and_label(Role::CheckBox, "Child").rect();
        let original = rect(&h);
        move_items(&mut h, Key::ArrowDown);
        assert_eq!(h.state().text, "- [ ] B\n- [x] A\n  detail\n  - [ ] Child");
        assert_eq!(rect(&h).left(), original.left());
        assert!(rect(&h).top() > original.top());
        h.get_by_role_and_label(Role::CheckBox, "Child").click();
        h.run();
        assert!(h.state().text.ends_with("- [x] Child"));
        h.check_accessibility();
    }
}

#[test]
fn movement_is_inactive_inside_code_and_source_view() {
    let mut h = end("- A\n- B");
    h.get_by_label("Edit source").click();
    h.run();
    move_items(&mut h, Key::ArrowUp);
    assert_eq!(h.state().text, "- A\n- B");
    let source = "- A\n- B\n  ```\n  - literal";
    let mut h = end(source);
    move_items(&mut h, Key::ArrowUp);
    assert_eq!(h.state().text, source);
}
