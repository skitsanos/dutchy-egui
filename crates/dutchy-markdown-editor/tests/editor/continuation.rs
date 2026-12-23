use super::*;

fn line_break(h: &mut Harness<'_, Note>) {
    h.key_press_modifiers(Modifiers::SHIFT, Key::Enter);
    h.run();
}

#[test]
fn shift_enter_aligns_to_the_body_without_creating_a_sibling() {
    for (source, indent) in [
        ("- Task", "  "),
        ("+ ", "  "),
        ("* [x] Done", "  "),
        ("10) Café", "    "),
        ("1. A\n   1. B\n      1. C", "         "),
        ("- A\n  - B\n    - [ ] C", "      "),
        ("- A\n\t- B", "      "),
    ] {
        let mut h = end(source);
        line_break(&mut h);
        assert_eq!(h.state().text, format!("{source}\n{indent}"));
        assert_eq!(h.state().changes, 1);
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
    }
}

#[test]
fn continued_lines_stay_in_the_item_and_enter_resumes_numbering() {
    let tail = "\n   2. B\n2. Outer";
    let mut h = before(&format!("1. A\n   1. Café{tail}"), tail);
    line_break(&mut h);
    for word in ["λ", "Next"] {
        h.event(Event::Text(word.into()));
        h.run();
        if word == "λ" {
            line_break(&mut h);
        }
    }
    let body = "1. A\n   1. Café\n      λ\n      Next";
    assert_eq!(h.state().text, format!("{body}{tail}"));
    press(&mut h, Key::Enter);
    assert_eq!(h.state().text, format!("{body}\n   2. \n   3. B\n2. Outer"));
}

#[test]
fn split_and_renumber_across_ten_preserves_continuation() {
    let mut h = before("8) A\r\n9) Caféλ\r\n10) C", "λ\r\n10) C");
    line_break(&mut h);
    assert_eq!(h.state().text, "8) A\r\n9) Café\r\n   λ\r\n10) C");
    let source = h.state().text.clone();
    let mut h = before(&source, &source[4..]);
    press(&mut h, Key::Enter);
    assert_eq!(h.state().text, "8) A\r\n9) \r\n10) Café\r\n    λ\r\n11) C");
}

#[test]
fn source_and_code_remain_literal() {
    let mut h = end("- A");
    h.get_by_label("Edit source").click();
    h.run();
    line_break(&mut h);
    assert_eq!(h.state().text, "- A\n");
    for source in ["Paragraph", "- A\n  ```\n  - literal", "```\n- literal"] {
        let mut h = end(source);
        line_break(&mut h);
        assert_eq!(h.state().text, format!("{source}\n"));
    }
}

#[test]
fn live_continuation_aligns_with_the_rendered_label() {
    fn find(shape: &egui::Shape) -> Option<&egui::Galley> {
        match shape {
            egui::Shape::Text(t) if t.galley.text().contains("Detail") => Some(&t.galley),
            egui::Shape::Vec(v) => v.iter().find_map(find),
            _ => None,
        }
    }
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        for source in [
            "- Label",
            "10) Label",
            "1. A\n   1. B\n      - [x] Label",
            "- Label\n  - Child\n\n  Detail",
            "- Label\nDetail",
            "1. A\n   - Label\nDetail",
            "> - Label\n> Detail",
            "> - Label\n>   - Child\n>\n>   Detail",
            "1. A\n   1. Label\n      - Child\n\n      Detail",
        ] {
            let mut h = note(source, mode, scale);
            focus(&mut h);
            command(&mut h, Key::A);
            press(&mut h, Key::ArrowRight);
            if !source.contains("Detail") {
                line_break(&mut h);
                h.event(Event::Text("Detail".into()));
                h.run();
            }
            let g = h
                .output()
                .shapes
                .iter()
                .find_map(|s| find(&s.shape))
                .unwrap();
            let x = |word: &str| {
                let index = g.text()[..g.text().find(word).unwrap()].chars().count();
                g.pos_from_cursor(egui::text::CCursor::new(index)).left()
            };
            assert!(
                (x("Label") - x("Detail")).abs() <= 1.0,
                "{source}: {} vs {}",
                x("Label"),
                x("Detail")
            );
            h.check_accessibility();
        }
    }
}

#[test]
fn repeated_breaks_keep_the_same_indent_before_typing() {
    let mut h = end("1. A\n   1. B");
    line_break(&mut h);
    line_break(&mut h);
    h.event(Event::Text("detail".into()));
    h.run();
    assert_eq!(h.state().text, "1. A\n   1. B\n      \n      detail");
    press(&mut h, Key::Enter);
    assert_eq!(
        h.state().text,
        "1. A\n   1. B\n      \n      detail\n   2. "
    );
}

#[test]
fn task_continuation_does_not_duplicate_checkbox_and_next_task_is_unchecked() {
    let mut h = end("- [x] Done");
    line_break(&mut h);
    h.event(Event::Text("note".into()));
    h.run();
    press(&mut h, Key::Enter);
    assert_eq!(h.state().text, "- [x] Done\n  note\n- [ ] ");
}

#[test]
fn empty_continuation_tracks_subsequent_width_and_depth_changes() {
    let mut h = before("8. A\n9. B\n   \n10. C", "\n9. B\n   \n10. C");
    press(&mut h, Key::Enter);
    assert_eq!(h.state().text, "8. A\n9. \n10. B\n    \n11. C");
    let mut h = before("- A\n- B\n  ", "\n  ");
    press(&mut h, Key::Tab);
    assert_eq!(h.state().text, "- A\n  - B\n    ");
}

fn promote(h: &mut Harness<'_, Note>) {
    h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    h.run();
}

#[test]
fn tab_on_a_continuation_moves_the_subtree_and_renumbers_both_levels() {
    let source = "1. A\n   1. B\n      1. First\n   2. C\n      note\n      café λ\n      - [x] Child\n        - Leaf\n   3. D\n2. E";
    let mut h = before(
        source,
        "λ\n      - [x] Child\n        - Leaf\n   3. D\n2. E",
    );
    press(&mut h, Key::Tab);
    assert_eq!(
        h.state().text,
        "1. A\n   1. B\n      1. First\n      2. C\n         note\n         café λ\n         - [x] Child\n           - Leaf\n   2. D\n2. E"
    );
    assert_eq!(h.state().changes, 1);
    promote(&mut h);
    assert_eq!(h.state().text, source);
    h.event(Event::Text("!".into()));
    h.run();
    assert_eq!(h.state().text, source.replace("λ", "!λ"));
}

#[test]
fn tab_immediately_after_shift_enter_keeps_the_empty_continuation_focused() {
    let mut h = end("- A\n- B");
    line_break(&mut h);
    press(&mut h, Key::Tab);
    assert_eq!(h.state().text, "- A\n  - B\n    ");
    h.event(Event::Text("detail".into()));
    h.run();
    promote(&mut h);
    assert_eq!(h.state().text, "- A\n- B\n  detail");
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, "- A\n  - B\n    detail");
}

#[test]
fn continuation_at_line_start_handles_marker_width_changes() {
    let source = "9) A\r\n10) B\r\n    detail\r\n    - Child\r\n11) C";
    let mut h = before(source, "    detail\r\n    - Child\r\n11) C");
    press(&mut h, Key::Tab);
    assert_eq!(
        h.state().text,
        "9) A\r\n   1) B\r\n      detail\r\n      - Child\r\n10) C"
    );
    promote(&mut h);
    assert_eq!(h.state().text, source);
}

#[test]
fn continuation_tab_skips_fenced_code_and_unrelated_indentation() {
    for source in [
        "- A\n- B\n  ```\n  code",
        "- A\n- B\n\n      code",
        "text\n  detail",
    ] {
        let mut h = end(source);
        press(&mut h, Key::Tab);
        assert_eq!(h.state().text, source);
        assert!(
            !h.get_by_role_and_label(Role::MultilineTextInput, "Markdown")
                .is_focused()
        );
    }
}

#[test]
fn promotion_rebases_space_indented_detail_below_a_tab_indented_marker() {
    let mut h = end("- A\n\t- B");
    line_break(&mut h);
    h.event(Event::Text("detail".into()));
    h.run();
    promote(&mut h);
    assert_eq!(h.state().text, "- A\n- B\n  detail");
}

#[test]
fn tab_from_detail_moves_the_child_checkbox_one_level_in_both_themes() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let source = "- A\n- B\n  detail\n  - [x] Child";
        let mut h = note(source, mode, scale);
        focus(&mut h);
        command(&mut h, Key::A);
        press(&mut h, Key::ArrowRight);
        for _ in "\n  - [x] Child".chars() {
            h.key_press(Key::ArrowLeft);
        }
        h.run();
        let x = |h: &Harness<'_, Note>| {
            h.get_by_role_and_label(Role::CheckBox, "Child")
                .rect()
                .left()
        };
        let initial = x(&h);
        press(&mut h, Key::Tab);
        assert!(x(&h) > initial);
        assert_eq!(h.state().text, "- A\n  - B\n    detail\n    - [x] Child");
        promote(&mut h);
        assert_eq!(x(&h), initial);
        assert_eq!(h.state().text, source);
        h.check_accessibility();
    }
}

#[test]
fn reversed_detail_selection_stays_on_the_same_text() {
    let mut h = end("1. A\n2. B\n   café");
    for _ in "café".chars() {
        h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
    }
    h.run();
    press(&mut h, Key::Tab);
    h.event(Event::Text("tea".into()));
    h.run();
    assert_eq!(h.state().text, "1. A\n   1. B\n      tea");
}

#[test]
fn shift_tab_from_a_child_detail_restarts_the_remaining_siblings() {
    let source = "1. A\n   1. B\n      detail\n   2. C\n   3. D\n2. E";
    let mut h = before(source, "\n   2. C\n   3. D\n2. E");
    promote(&mut h);
    assert_eq!(
        h.state().text,
        "1. A\n2. B\n   detail\n   1. C\n   2. D\n3. E"
    );
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, source);
}

#[test]
fn continuation_tab_keeps_code_contents_literal() {
    let mut h = before(
        "- A\n- B\n  detail\n  ```\n  \tcode\n  ```",
        "\n  ```\n  \tcode\n  ```",
    );
    press(&mut h, Key::Tab);
    assert_eq!(
        h.state().text,
        "- A\n  - B\n    detail\n    ```\n    \tcode\n    ```"
    );
}

#[test]
fn enter_splits_a_nested_continuation_and_moves_the_tail_across_ten() {
    let tail = "λ\r\n      more\r\n      - Child\r\n   10) Next\r\n2. Outer";
    let source = format!("1. Parent\r\n\r\n   9) A\r\n      café{tail}");
    let mut h = before(&source, tail);
    press(&mut h, Key::Enter);
    let split = "1. Parent\r\n\r\n   9) A\r\n      café\r\n   10) λ\r\n       more\r\n       - Child\r\n   11) Next\r\n2. Outer";
    assert_eq!(h.state().text, split);
    assert_eq!(h.state().changes, 1);
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, source);
}

#[test]
fn enter_at_continuation_start_reuses_the_line_and_keeps_the_caret() {
    let source = "1. A\n   1. B\n      1. C\n         detail\n      2. D\n   2. E\n2. F";
    for spaces in [0, 4, 9] {
        let suffix = format!("{}detail\n      2. D\n   2. E\n2. F", " ".repeat(spaces));
        let mut h = before(source, &suffix);
        press(&mut h, Key::Enter);
        h.event(Event::Text("λ".into()));
        h.run();
        assert_eq!(
            h.state().text,
            "1. A\n   1. B\n      1. C\n      2. λdetail\n      3. D\n   2. E\n2. F"
        );
    }
}

#[test]
fn enter_on_an_empty_continuation_creates_an_unchecked_sibling() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = note("- Parent\n  - [x] Done", mode, scale);
        focus(&mut h);
        command(&mut h, Key::A);
        press(&mut h, Key::ArrowRight);
        line_break(&mut h);
        press(&mut h, Key::Enter);
        h.event(Event::Text("Next".into()));
        h.run();
        assert_eq!(h.state().text, "- Parent\n  - [x] Done\n  - [ ] Next");
        let x = |label| h.get_by_role_and_label(Role::CheckBox, label).rect().left();
        assert_eq!(x("Done"), x("Next"));
        h.check_accessibility();
    }
}

#[test]
fn enter_over_a_selection_in_one_line_splits_the_item() {
    for (source, span, expected) in [
        ("- Alpha\n- B", "ph", "- Al\n- a\n- B"),
        ("1. Café λ\n2. B", "fé ", "1. Ca\n2. λ\n3. B"),
        (
            "- [x] Alpha\r\n- [ ] B",
            "ph",
            "- [x] Al\r\n- [ ] a\r\n- [ ] B",
        ),
        (
            "9. Alpha\n   - Kid\n10. B",
            "ph",
            "9. Al\n10. a\n    - Kid\n11. B",
        ),
        ("- A\n  detail\n- B", "ta", "- A\n  de\n- il\n- B"),
    ] {
        for reverse in [false, true] {
            let mut h = selection::select(source, span, reverse);
            h.key_press(Key::Enter);
            h.run();
            assert_eq!(h.state().text, expected, "{source:?}");
            command(&mut h, Key::Z);
            assert_eq!(h.state().text, source);
        }
    }
}

#[test]
fn split_under_a_wider_marker_keeps_the_children_nested() {
    for (suffix, expected) in [
        (
            "pha\n   - Kid",
            "9. Al\n10. pha\n    - Kid\n    - Two\n11. B",
        ),
        ("\n   - Kid", "9. Alpha\n10. \n    - Kid\n    - Two\n11. B"),
    ] {
        let source = "9. Alpha\n   - Kid\n   - Two\n10. B";
        let mut h = before(source, &source[source.find(suffix).unwrap()..]);
        press(&mut h, Key::Enter);
        assert_eq!(h.state().text, expected);
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
    }
}
