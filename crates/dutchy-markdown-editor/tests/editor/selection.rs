use super::*;

pub(super) fn select(source: &str, span: &str, reverse: bool) -> Harness<'static, Note> {
    let start = source.find(span).unwrap();
    let at = if reverse { start + span.len() } else { start };
    let mut h = before(source, &source[at..]);
    let key = if reverse {
        Key::ArrowLeft
    } else {
        Key::ArrowRight
    };
    for _ in span.chars() {
        h.key_press_modifiers(Modifiers::SHIFT, key);
    }
    h.run();
    h
}

fn outdent(h: &mut Harness<'_, Note>) {
    h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    h.run();
}

#[test]
fn nested_selection_crossing_back_to_a_parent_level_moves_each_root_once() {
    let source = "1. A\n   1. B\n   2. C\n      café\n      - leaf\n2. D\n   note\n   1. E\n3. F";
    for reverse in [false, true] {
        let mut h = select(source, "fé\n      - leaf\n2. D\n   no", reverse);
        press(&mut h, Key::Tab);
        assert_eq!(
            h.state().text,
            "1. A\n   1. B\n      1. C\n         café\n         - leaf\n   2. D\n      note\n      1. E\n2. F"
        );
        assert_eq!(h.state().changes, 1);
        outdent(&mut h);
        assert_eq!(h.state().text, source);
        h.event(Event::Text("!".into()));
        h.run();
        assert_eq!(
            h.state().text,
            "1. A\n   1. B\n   2. C\n      ca!te\n   3. E\n2. F"
        );
    }
}

#[test]
fn selected_siblings_preserve_children_and_continuations_across_ten() {
    let source =
        "8) A\r\n9) B\r\n   café\r\n   1. C\r\n10) D\r\n    note\r\n    - [x] Child\r\n11) E";
    let mut h = select(source, "café\r\n   1. C\r\n10) D", true);
    press(&mut h, Key::Tab);
    let nested = "8) A\r\n   1) B\r\n      café\r\n      1. C\r\n   2) D\r\n      note\r\n      - [x] Child\r\n9) E";
    assert_eq!(h.state().text, nested);
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, source);
    command(&mut h, Key::Y);
    assert_eq!(h.state().text, nested);
    outdent(&mut h);
    assert_eq!(h.state().text, source);
}

#[test]
fn selection_ending_at_next_line_start_excludes_that_item() {
    let source = "1. A\n2. B\n   1. C\n3. D\n4. E";
    let mut h = select(source, "2. B\n   1. C\n3. D\n", false);
    press(&mut h, Key::Tab);
    assert_eq!(h.state().text, "1. A\n   1. B\n      1. C\n   2. D\n2. E");
    outdent(&mut h);
    assert_eq!(h.state().text, source);
}

#[test]
fn selection_extending_into_prose_is_not_partially_moved() {
    let source = "- A\n- B\n- C\n\nOutside";
    let mut h = select(source, "B\n- C\n\nOut", false);
    press(&mut h, Key::Tab);
    assert_eq!(h.state().text, source);
    assert_eq!(h.state().changes, 0);
}

#[test]
fn promoting_a_middle_range_renumbers_both_levels_and_keeps_remaining_children() {
    let source =
        "1. A\n   1. B\n   2. C\n      note\n   3. D\n      1. leaf\n   4. E\n   5. F\n2. G";
    let mut h = select(source, "C\n      note\n   3. D", false);
    outdent(&mut h);
    assert_eq!(
        h.state().text,
        "1. A\n   1. B\n2. C\n   note\n3. D\n   1. leaf\n   2. E\n   3. F\n4. G"
    );
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, source);
}

#[test]
fn selected_tasks_move_together_with_an_unselected_child() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = note("- A\n- [x] B\n  note\n- [ ] C\n  - [x] Child", mode, scale);
        focus(&mut h);
        command(&mut h, Key::A);
        press(&mut h, Key::ArrowRight);
        for _ in "\n  - [x] Child".chars() {
            h.key_press(Key::ArrowLeft);
        }
        for _ in "B\n  note\n- [ ] C".chars() {
            h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
        }
        h.run();
        let positions = |h: &Harness<'_, Note>| {
            ["B", "C", "Child"]
                .map(|label| h.get_by_role_and_label(Role::CheckBox, label).rect().left())
        };
        let original = positions(&h);
        press(&mut h, Key::Tab);
        let nested = positions(&h);
        assert_eq!(nested[0], nested[1]);
        assert!(nested[2] > nested[1]);
        assert!(nested.iter().zip(original).all(|(x, old)| *x > old));
        assert_eq!(
            h.state().text,
            "- A\n  - [x] B\n    note\n  - [ ] C\n    - [x] Child"
        );
        outdent(&mut h);
        assert_eq!(positions(&h), original);
        h.check_accessibility();
    }
}

#[test]
fn invalid_destination_leaves_the_entire_selection_in_place() {
    for (source, span, out) in [
        ("1. A\n2. B\n3. C", "A\n2. B", false),
        ("1. A\n   1. B\n2. C", "B\n2. C", true),
    ] {
        let mut h = select(source, span, true);
        if out {
            outdent(&mut h);
        } else {
            press(&mut h, Key::Tab);
        }
        assert_eq!(h.state().text, source);
        assert_eq!(h.state().changes, 0);
    }
}

#[test]
fn loose_siblings_keep_blank_lines_and_number_under_the_previous_item() {
    let source = "1. A\n   1. Child\n\n2. B\n\n3. C\n   note\n\n4. D";
    let mut h = select(source, "B\n\n3. C", false);
    press(&mut h, Key::Tab);
    assert_eq!(
        h.state().text,
        "1. A\n   1. Child\n\n   2. B\n\n   3. C\n      note\n\n2. D"
    );
    outdent(&mut h);
    assert_eq!(h.state().text, source);
}

#[test]
fn remove_selected_nested_items_and_unselected_descendants_in_one_edit() {
    let source = "1. A\n   1. B\n      café\n      - leaf\n   2. C\n      note\n      - [x] Child\n   3. D\n2. E";
    let expected = "1. A\n   1. D\n2. E";
    for (key, reverse) in [(Key::Backspace, true), (Key::Delete, false)] {
        let mut h = select(source, "fé\n      - leaf\n   2. C", reverse);
        press(&mut h, key);
        assert_eq!(h.state().text, expected);
        assert_eq!(h.state().changes, 1);
        assert!(h.query_by_role(Role::CheckBox).is_none());
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
        command(&mut h, Key::Y);
        assert_eq!(h.state().text, expected);
        h.event(Event::Text("λ".into()));
        h.run();
        assert_eq!(h.state().text, "1. A\n   1. λD\n2. E");
    }
}

#[test]
fn remove_selected_items_across_levels_and_realign_survivors_across_ten() {
    let source =
        "8) A\r\n   1. B\r\n   2. C\r\n9) D\r\n   more\r\n10) E\r\n    - [x] Child\r\n11) F";
    let mut h = select(source, "C\r\n9) D\r\n   mo", true);
    press(&mut h, Key::Delete);
    assert_eq!(
        h.state().text,
        "8) A\r\n   1. B\r\n9) E\r\n   - [x] Child\r\n10) F"
    );
    h.event(Event::Text("!".into()));
    h.run();
    assert!(h.state().text.contains("9) !E"));
}

#[test]
fn remove_selected_items_respects_line_boundaries_and_document_end() {
    for (source, span, expected) in [
        ("- A\n- B\n- C\n- D", "B\n- C\n", "- A\n- D"),
        ("- A\r\n- B\r\n- C\r\n  detail", "B\r\n- C", "- A"),
        ("- A\n- B\n- C\n", "B\n- C", "- A\n"),
        ("- A\n- B\n  - C\n  - D\n- E", "B\n  - C", "- A\n- E"),
        ("- A\n- B\n  - C", "A\n- B", ""),
        ("1. A\n2. B\n3. C\n\nAfter", "B\n3. C", "1. A\n\nAfter"),
    ] {
        let mut h = select(source, span, false);
        press(&mut h, Key::Backspace);
        assert_eq!(h.state().text, expected, "{source:?}");
    }
}

#[test]
fn ordinary_text_selections_do_not_expand_to_items() {
    for (source, span) in [
        ("- Alpha\n  detail\n- B", "ha\n  de"),
        ("- Alpha\n- B\n\nOutside", "ha\n- B\n\nOut"),
        ("- Alpha\n\nOutside\n\n- Bravo", "ha\n\nOutside\n\n- Br"),
        (
            "- Alpha\n- Beta\n  ```\n  code\n  ```",
            "ha\n- Beta\n  ```\n  co",
        ),
    ] {
        let mut h = select(source, span, true);
        press(&mut h, Key::Delete);
        assert_eq!(h.state().text, source.replace(span, ""));
    }
}

#[test]
fn remove_selected_tasks_keeps_surviving_checkbox_aligned() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = note(
            "8. A\n9. B\n10. C\n    - [x] Child\n11. D\n    - [ ] Keep",
            mode,
            scale,
        );
        focus(&mut h);
        command(&mut h, Key::A);
        press(&mut h, Key::ArrowLeft);
        for _ in "8. A\n9. ".chars() {
            h.key_press(Key::ArrowRight);
        }
        for _ in "B\n10. C".chars() {
            h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
        }
        h.run();
        let x = |h: &Harness<'_, Note>| {
            h.get_by_role_and_label(Role::CheckBox, "Keep")
                .rect()
                .left()
        };
        let initial = x(&h);
        press(&mut h, Key::Delete);
        assert_eq!(h.state().text, "8. A\n9. D\n   - [ ] Keep");
        assert_eq!(x(&h), initial);
        assert!(h.query_by_role_and_label(Role::CheckBox, "Child").is_none());
        h.check_accessibility();
    }
}

#[test]
fn source_deletion_leaves_unselected_syntax_and_children_literal() {
    let mut h = select("- A\n- B\n  - Child", "A\n- B", true);
    h.get_by_label("Edit source").click();
    h.run();
    press(&mut h, Key::Delete);
    assert_eq!(h.state().text, "- \n  - Child");
}

#[test]
fn enter_replaces_nested_items_and_descendants_in_one_edit() {
    let source = "1. A\n   1. B\n      café\n      - leaf\n   2. C\n      note\n      - [x] Child\n   3. D\n2. E";
    let expected = "1. A\n   1. \n   2. D\n2. E";
    for reverse in [true, false] {
        let mut h = select(source, "fé\n      - leaf\n   2. C", reverse);
        press(&mut h, Key::Enter);
        assert_eq!(h.state().text, expected);
        assert_eq!(h.state().changes, 1);
        assert!(h.query_by_role(Role::CheckBox).is_none());
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
        command(&mut h, Key::Y);
        assert_eq!(h.state().text, expected);
        h.event(Event::Text("λ".into()));
        h.run();
        assert_eq!(h.state().text, "1. A\n   1. λ\n   2. D\n2. E");
    }
}

#[test]
fn enter_replaces_items_at_the_first_level_and_realigns_surviving_children() {
    let source =
        "8) A\r\n   1. B\r\n   2. C\r\n9) D\r\n   more\r\n10) E\r\n    - [x] Child\r\n11) F";
    let mut h = select(source, "C\r\n9) D\r\n   mo", true);
    press(&mut h, Key::Enter);
    assert_eq!(
        h.state().text,
        "8) A\r\n   1. B\r\n   2. \r\n9) E\r\n   - [x] Child\r\n10) F"
    );
}

#[test]
fn enter_replaces_items_preserving_marker_separator_and_end_boundary() {
    for (source, span, expected) in [
        ("- A\n- B\n- C\n- D", "B\n- C\n", "- A\n- \n- D"),
        ("+ A\n+ B\n  + C\n  + D\n+ E", "B\n  + C", "+ A\n+ \n+ E"),
        ("8) A\n9) B\n10) C", "A\n9) B", "8) \n9) C"),
        ("1. A\n2. B\n3. C\n\nAfter", "B\n3. C", "1. A\n2. \n\nAfter"),
        ("* A\n* B\n  detail", "A\n* B", "* "),
        ("- A\r\n- B\r\n", "A\r\n- B", "- \r\n"),
    ] {
        let mut h = select(source, span, false);
        press(&mut h, Key::Enter);
        assert_eq!(h.state().text, expected, "{source:?}");
    }
}

#[test]
fn enter_on_selected_tasks_starts_one_unchecked_task() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = note("- A\n  - [x] B\n  - [x] C", mode, scale);
        focus(&mut h);
        command(&mut h, Key::A);
        press(&mut h, Key::ArrowRight);
        for _ in "B\n  - [x] C".chars() {
            h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
        }
        h.run();
        let x = |h: &Harness<'_, Note>, label| {
            h.get_by_role_and_label(Role::CheckBox, label).rect().left()
        };
        let original = x(&h, "B");
        press(&mut h, Key::Enter);
        h.event(Event::Text("Next".into()));
        h.run();
        assert_eq!(h.state().text, "- A\n  - [ ] Next");
        assert_eq!(x(&h, "Next"), original);
        h.check_accessibility();
    }
}

#[test]
fn enter_on_empty_replacement_promotes_the_first_child() {
    let mut h = select("1. A\n   1. B\n   2. C\n   3. D\n2. E", "B\n   2. C", false);
    press(&mut h, Key::Enter);
    assert_eq!(h.state().text, "1. A\n   1. \n   2. D\n2. E");
    press(&mut h, Key::Enter);
    assert_eq!(h.state().text, "1. A\n2. \n   1. D\n3. E");
}

#[test]
fn ordinary_enter_selections_use_literal_newlines() {
    for (source, span) in [
        ("- Alpha\n  detail\n- B", "ha\n  de"),
        ("- Alpha\n- B\n\nOutside", "ha\n- B\n\nOut"),
        ("```\n- Alpha\n- Beta\n```", "ha\n- Be"),
    ] {
        let mut h = select(source, span, true);
        press(&mut h, Key::Enter);
        assert_eq!(h.state().text, source.replace(span, "\n"));
    }
    let mut h = select("- A\n- B\n  - Child", "A\n- B", true);
    h.get_by_label("Edit source").click();
    h.run();
    press(&mut h, Key::Enter);
    assert_eq!(h.state().text, "- \n\n  - Child");
}

#[test]
fn empty_first_child_keeps_later_task_offsets_in_source_coordinates() {
    let source = "1. Café\n   1. B\n   2. C\n   3. D\n2. λ\n   - [ ] Keep";
    let mut h = select(source, "B\n   2. C", false);
    press(&mut h, Key::Enter);
    h.get_by_role_and_label(Role::CheckBox, "Keep").click();
    h.run();
    assert_eq!(
        h.state().text,
        "1. Café\n   1. \n   2. D\n2. λ\n   - [x] Keep"
    );
}
mod clipboard;
mod movement;
mod shift_enter;
