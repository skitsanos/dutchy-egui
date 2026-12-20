use super::*;

#[test]
fn joins_text_at_the_caret_and_undo_restores_both_rows() {
    for (first, second, expected) in [
        ("- Café", "- λ", "- Café λ"),
        ("- [x] Café", "- [ ] λ", "- [x] Café λ"),
        ("8) Café", "9) λ", "8) Café λ"),
        ("- Café ", "- λ", "- Café λ"),
        ("- ", "- λ", "- λ"),
        ("- Café", "- ", "- Café"),
        ("-", "- λ", "- λ"),
    ] {
        let suffix = format!("\r\n{second}");
        let source = format!("{first}{suffix}");
        let mut h = before(&source, &suffix);
        press(&mut h, Key::Delete);
        assert_eq!(h.state().text, expected);
        assert_eq!(h.state().changes, 1);
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
        command(&mut h, Key::Y);
        assert_eq!(h.state().text, expected);
    }
    let mut h = before("- Café\n- λ", "\n- λ");
    press(&mut h, Key::Delete);
    h.event(Event::Text("!".into()));
    h.run();
    assert_eq!(h.state().text, "- Café! λ");
}

#[test]
fn joins_adjacent_rows_across_levels_and_rebases_descendants() {
    for (first, rest, merged) in [
        (
            "1. A\n   1. B\n      1. C",
            "\n      2. D\n      3. E\n   2. F\n2. G",
            "1. A\n   1. B\n      1. C D\n      2. E\n   2. F\n2. G",
        ),
        (
            "1. A",
            "\n   1. B\n   2. C\n   3. D\n2. E",
            "1. A B\n   1. C\n   2. D\n2. E",
        ),
        (
            "1. A",
            "\n   1. B\n      1. C\n   2. D\n2. E",
            "1. A B\n   1. C\n   2. D\n2. E",
        ),
        (
            "1. A\n   1. B",
            "\n2. C\n   1. D\n3. E",
            "1. A\n   1. B C\n      1. D\n2. E",
        ),
        (
            "9) A",
            "\n10) B\n    - Child\n      - Leaf\n11) C\n    - Tail",
            "9) A B\n   - Child\n     - Leaf\n10) C\n    - Tail",
        ),
    ] {
        let source = format!("{first}{rest}");
        let mut h = before(&source, rest);
        press(&mut h, Key::Delete);
        assert_eq!(h.state().text, merged);
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
    }
}

#[test]
fn normal_delete_stays_literal_outside_adjacent_list_boundaries() {
    for (source, suffix, expected) in [
        ("- AB\n- C", "B\n- C", "- A\n- C"),
        ("- A\n\n- B", "\n\n- B", "- A\n- B"),
        (
            "- A\n  continuation\n- B",
            "\n  continuation\n- B",
            "- A continuation\n- B",
        ),
        ("```\n- A\n- B\n```", "\n- B\n```", "```\n- A- B\n```"),
        ("- Last", "", "- Last"),
    ] {
        let mut h = before(source, suffix);
        press(&mut h, Key::Delete);
        assert_eq!(h.state().text, expected);
    }
    let mut h = before("- A\n- B", "\n- B");
    h.get_by_label("Edit source").click();
    h.run();
    press(&mut h, Key::Delete);
    assert_eq!(h.state().text, "- A- B");
    let mut h = before("- A\n- B", "\n- B");
    h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
    h.run();
    press(&mut h, Key::Delete);
    assert_eq!(h.state().text, "- A- B");
}

#[test]
fn merged_tasks_keep_only_the_first_checkbox_and_realign_children() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = note("- [x] A\n  - [ ] B\n    - [ ] Child", mode, scale);
        focus(&mut h);
        command(&mut h, Key::A);
        press(&mut h, Key::ArrowLeft);
        for _ in "- [x] A".chars() {
            h.key_press(Key::ArrowRight);
        }
        h.run();
        let x = |h: &Harness<'_, Note>, name: &str| {
            h.get_by_role_and_label(Role::CheckBox, name).rect().left()
        };
        let before = x(&h, "Child");
        let parent = x(&h, "A");
        press(&mut h, Key::Delete);
        assert_eq!(h.state().text, "- [x] A B\n  - [ ] Child");
        assert_eq!(x(&h, "A B"), parent);
        assert!(x(&h, "Child") < before);
        assert!(h.query_by_role_and_label(Role::CheckBox, "B").is_none());
        h.check_accessibility();
    }
}

#[test]
fn continuation_joins_work_from_either_side_and_keep_the_caret() {
    for (left, break_indent, right) in [
        ("- [x] Café", "\r\n  ", "λ\r\n- [ ] Next"),
        (
            "1. A\n   1. B\n      1. Café\n         note",
            "\n         ",
            "λ\n      2. C\n   2. D\n2. E",
        ),
        ("- A\n  - B\n    note", "\n\t", "λ\n    - Child"),
    ] {
        let source = format!("{left}{break_indent}{right}");
        for key in [Key::Backspace, Key::Delete] {
            let offset = if key == Key::Delete {
                left.len()
            } else {
                left.len() + break_indent.len()
            };
            let mut h = before(&source, &source[offset..]);
            press(&mut h, key);
            let merged = format!("{left} {right}");
            assert_eq!(h.state().text, merged);
            assert_eq!(h.state().changes, 1);
            command(&mut h, Key::Z);
            assert_eq!(h.state().text, source);
            command(&mut h, Key::Y);
            assert_eq!(h.state().text, merged);
            h.event(Event::Text("!".into()));
            h.run();
            assert_eq!(h.state().text, format!("{left}! {right}"));
        }
    }
}

#[test]
fn delete_from_continuation_absorbs_next_item_and_renumbers_only_affected_lists() {
    for (first, rest, merged) in [
        (
            "1. A\n   1. B\n      note",
            "\n   2. C\n   3. D\n2. E",
            "1. A\n   1. B\n      note C\n   2. D\n2. E",
        ),
        (
            "1. A\n   1. B\n      note",
            "\n      1. C\n      2. D\n      3. E\n   2. F",
            "1. A\n   1. B\n      note C\n      1. D\n      2. E\n   2. F",
        ),
        (
            "1. A\n   1. B\n      note",
            "\n2. C\n   detail\n   1. D\n3. E",
            "1. A\n   1. B\n      note C\n      detail\n      1. D\n2. E",
        ),
        (
            "8) A\n   detail",
            "\n9) B\n10) C\n    child",
            "8) A\n   detail B\n9) C\n   child",
        ),
    ] {
        let source = format!("{first}{rest}");
        let mut h = before(&source, rest);
        press(&mut h, Key::Delete);
        assert_eq!(h.state().text, merged);
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
    }
}

#[test]
fn empty_continuation_backspace_removes_the_break_in_one_step() {
    let mut h = end("- A\n  - [x] B");
    h.key_press_modifiers(Modifiers::SHIFT, Key::Enter);
    h.run();
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().text, "- A\n  - [x] B");
}

#[test]
fn backspace_at_physical_or_visible_start_joins_without_duplicate_spaces() {
    for suffix in ["  two", "two"] {
        let mut h = before("- A\n  one \n  two", suffix);
        press(&mut h, Key::Backspace);
        assert_eq!(h.state().text, "- A\n  one two");
    }
}

#[test]
fn joining_from_task_detail_preserves_parent_and_promotes_grandchild() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let source = "- [x] A\n  detail\n  - [ ] B\n    - [x] Child";
        let mut h = note(source, mode, scale);
        focus(&mut h);
        command(&mut h, Key::A);
        press(&mut h, Key::ArrowRight);
        for _ in "\n  - [ ] B\n    - [x] Child".chars() {
            h.key_press(Key::ArrowLeft);
        }
        h.run();
        let x = |h: &Harness<'_, Note>, name: &str| {
            h.get_by_role_and_label(Role::CheckBox, name).rect().left()
        };
        let child = x(&h, "Child");
        let parent = x(&h, "A");
        press(&mut h, Key::Delete);
        assert_eq!(h.state().text, "- [x] A\n  detail B\n  - [x] Child");
        assert!(x(&h, "Child") < child);
        assert_eq!(x(&h, "A"), parent);
        assert!(h.query_by_role_and_label(Role::CheckBox, "B").is_none());
        h.check_accessibility();
    }
}

#[test]
fn continuation_interior_selection_and_code_keep_native_deletion() {
    let mut h = before("- A\n  ab\n  cd", "b\n  cd");
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().text, "- A\n  b\n  cd");
    press(&mut h, Key::Delete);
    assert_eq!(h.state().text, "- A\n  \n  cd");
    let mut h = before("- A\n  one\n  two", "two");
    h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
    h.run();
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().text, "- A\n  one\n  wo");
    let mut h = before("- A\n  one\n  two", "two");
    h.get_by_label("Edit source").click();
    h.run();
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().text, "- A\n  one\n two");
    let mut h = before("- A\n  ```\n  one\n  two\n  ```", "two\n  ```");
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().text, "- A\n  ```\n  one\n two\n  ```");
}
