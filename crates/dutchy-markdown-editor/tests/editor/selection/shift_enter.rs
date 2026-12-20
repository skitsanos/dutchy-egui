use super::*;

fn replace(h: &mut Harness<'_, Note>) {
    h.key_press_modifiers(Modifiers::SHIFT, Key::Enter);
    h.run();
}

#[test]
fn nested_siblings_become_one_continuation_in_either_direction() {
    let source = "1. A\n   1. B\n      prior\n   2. C\n      café\n      - leaf\n   3. D\n      note\n      - [x] Child\n   4. E\n2. F";
    let expected = "1. A\n   1. B\n      prior\n      \n   2. E\n2. F";
    for reverse in [true, false] {
        let mut h = select(source, "fé\n      - leaf\n   3. D", reverse);
        replace(&mut h);
        assert_eq!(h.state().text, expected);
        assert_eq!(h.state().changes, 1);
        assert!(h.query_by_role(Role::CheckBox).is_none());
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
        command(&mut h, Key::Y);
        assert_eq!(h.state().text, expected);
        h.event(Event::Text("λ".into()));
        h.run();
        assert_eq!(h.state().text, expected.replace("      \n", "      λ\n"));
        press(&mut h, Key::Enter);
        assert!(h.state().text.ends_with("λ\n   2. \n   3. E\n2. F"));
    }
}

#[test]
fn first_children_continue_the_parent_and_restart_siblings() {
    let source = "1. A\n   1. B\n      1. C\n      2. D\n      3. E\n   2. F\n2. G";
    let mut h = select(source, "C\n      2. D\n", true);
    replace(&mut h);
    assert_eq!(
        h.state().text,
        "1. A\n   1. B\n      \n      1. E\n   2. F\n2. G"
    );
    h.event(Event::Text("detail".into()));
    h.run();
    assert_eq!(
        h.state().text,
        "1. A\n   1. B\n      detail\n      1. E\n   2. F\n2. G"
    );
}

#[test]
fn previous_sibling_keeps_its_subtree_and_receives_the_caret_before_it() {
    let source = "8) A\r\n   1. keep\r\n9) B\r\n10) C\r\n11) D\r\n    - child";
    let mut h = select(source, "B\r\n10) C", false);
    replace(&mut h);
    h.event(Event::Text("detail".into()));
    h.run();
    assert_eq!(
        h.state().text,
        "8) A\r\n   detail\r\n   1. keep\r\n9) D\r\n   - child"
    );
}

#[test]
fn continuation_uses_the_previous_body_column_and_preserves_task_state() {
    for (source, span, expected) in [
        ("10. A\n11. B\n12. C", "B\n12. C", "10. A\n    "),
        (
            "- [x] A\n- [ ] B\n- [x] C\n  - leaf",
            "B\n- [x] C",
            "- [x] A\n  ",
        ),
        (
            "1. A\n   1. B\n   2. C\n2. D\n3. E",
            "C\n2. D",
            "1. A\n   1. B\n      \n2. E",
        ),
        ("- A\n- B\n- C\n\nAfter", "B\n- C", "- A\n  \n\nAfter"),
    ] {
        let mut h = select(source, span, false);
        replace(&mut h);
        assert_eq!(h.state().text, expected, "{source:?}");
    }
}

#[test]
fn no_previous_item_keeps_selection_intact() {
    for source in ["- A\n- B", "- earlier\n\nOutside\n\n- A\n- B"] {
        let mut h = select(source, "A\n- B", true);
        replace(&mut h);
        assert_eq!(h.state().text, source);
        assert_eq!(h.state().changes, 0);
        h.event(Event::Text("New".into()));
        h.run();
        assert_eq!(h.state().text, source.replace("A\n- B", "New"));
    }
}

#[test]
fn replacing_children_preserves_parent_checkbox_and_following_sibling() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = note("- [x] Parent\n  - B\n  - C\n  - [ ] Keep", mode, scale);
        focus(&mut h);
        command(&mut h, Key::A);
        press(&mut h, Key::ArrowRight);
        for _ in "\n  - [ ] Keep".chars() {
            h.key_press(Key::ArrowLeft);
        }
        for _ in "B\n  - C".chars() {
            h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
        }
        h.run();
        let x = |h: &Harness<'_, Note>| {
            h.get_by_role_and_label(Role::CheckBox, "Keep")
                .rect()
                .left()
        };
        let original = x(&h);
        replace(&mut h);
        h.event(Event::Text("detail".into()));
        h.run();
        assert_eq!(h.state().text, "- [x] Parent\n  detail\n  - [ ] Keep");
        assert_eq!(x(&h), original);
        h.check_accessibility();
    }
}

#[test]
fn source_code_and_non_list_ranges_keep_native_selection_replacement() {
    for (source, span) in [
        ("- Alpha\n- Beta\n\nOutside", "ha\n- Beta\n\nOut"),
        ("```\n- Alpha\n- Beta\n```", "ha\n- Be"),
    ] {
        let mut h = select(source, span, true);
        replace(&mut h);
        assert_eq!(h.state().text, source.replace(span, "\n"));
    }
    let mut h = select("- A\n- B\n- C\n  - Child", "B\n- C", true);
    h.get_by_label("Edit source").click();
    h.run();
    replace(&mut h);
    assert_eq!(h.state().text, "- A\n- \n\n  - Child");
}
