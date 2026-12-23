use super::*;

fn end(source: &str) -> Harness<'static, Note> {
    let mut h = note(source, Mode::Light, 1.0);
    focus(&mut h);
    command(&mut h, Key::A);
    press(&mut h, Key::ArrowRight);
    h
}

fn press(h: &mut Harness<'_, Note>, key: Key) {
    h.key_press(key);
    h.run();
}

#[test]
fn enter_continues_then_exits_and_undo_restores_the_marker() {
    for (source, next) in [
        ("- café", "- "),
        ("* one", "* "),
        ("9. last", "10. "),
        ("2) item", "3) "),
        ("- [x] done", "- [ ] "),
        ("+ [ ] todo", "+ [ ] "),
    ] {
        let mut h = end(source);
        press(&mut h, Key::Enter);
        let continued = format!("{source}\n{next}");
        assert_eq!(h.state().text, continued);
        press(&mut h, Key::Enter);
        assert_eq!(h.state().text, format!("{source}\n"));
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, continued);
    }
}

#[test]
fn three_levels_tab_outdent_and_continue() {
    let mut h = end("- A\n  - B\n  - C");
    press(&mut h, Key::Tab);
    assert_eq!(h.state().text, "- A\n  - B\n    - C");
    h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    h.run();
    assert_eq!(h.state().text, "- A\n  - B\n  - C");
    press(&mut h, Key::Tab);
    press(&mut h, Key::Enter);
    assert_eq!(h.state().text, "- A\n  - B\n    - C\n    - ");
    press(&mut h, Key::Enter);
    assert_eq!(h.state().text, "- A\n  - B\n    - C\n  - ");
    press(&mut h, Key::Enter);
    assert_eq!(h.state().text, "- A\n  - B\n    - C\n- ");
    press(&mut h, Key::Enter);
    assert_eq!(h.state().text, "- A\n  - B\n    - C\n");
}

#[test]
fn checkboxes_work_by_pointer_and_keyboard_at_multiple_depths() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let source = "- [x] Parent\n  - Child\n    - [ ] Café";
        let mut h = note(source, mode, scale);
        let parent = h.get_by_role_and_label(Role::CheckBox, "Parent").rect();
        let child = h.get_by_role_and_label(Role::CheckBox, "Café");
        assert!(child.rect().left() > parent.left());
        child.click();
        h.run();
        assert_eq!(h.state().text, source.replace("[ ]", "[x]"));
        assert_eq!(h.state().changes, 1);
        h.get_by_role_and_label(Role::CheckBox, "Parent").focus();
        h.run();
        press(&mut h, Key::Space);
        assert_eq!(h.state().text, "- [ ] Parent\n  - Child\n    - [x] Café");
        h.check_accessibility();
    }
}

#[test]
fn fenced_code_and_source_view_keep_literal_input() {
    let mut h = end("```md\n- [ ] literal");
    press(&mut h, Key::Enter);
    assert_eq!(h.state().text, "```md\n- [ ] literal\n");
    assert!(h.query_by_role(Role::CheckBox).is_none());
    let mut h = end("- [ ] raw");
    h.get_by_label("Edit source").click();
    h.run();
    press(&mut h, Key::Enter);
    assert_eq!(h.state().text, "- [ ] raw\n");
    assert!(h.query_by_role(Role::CheckBox).is_none());
}

#[test]
fn nested_subtree_moves_together_under_a_wide_ordered_marker() {
    let source = "10. One\n11. Two\n    - [x] Child\n      - Leaf\n12. Last";
    let mut h = end(source);
    for _ in 0.."\n    - [x] Child\n      - Leaf\n11. Last".chars().count() {
        h.key_press(Key::ArrowLeft);
    }
    h.run();
    press(&mut h, Key::Tab);
    assert_eq!(
        h.state().text,
        "10. One\n    1. Two\n       - [x] Child\n         - Leaf\n11. Last"
    );
    h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    h.run();
    assert_eq!(h.state().text, source);
    h.event(Event::Text("!".into()));
    h.run();
    assert!(h.state().text.contains("Two!\n"));
}

#[test]
fn enter_splits_unicode_at_caret_preserving_crlf_and_task_state() {
    let mut h = end("- A\r\n  - [X] Caféλ");
    press(&mut h, Key::ArrowLeft);
    press(&mut h, Key::Enter);
    assert_eq!(h.state().text, "- A\r\n  - [X] Café\r\n  - [ ] λ");
}

#[test]
fn text_before_enter_in_one_frame_stays_on_the_original_line() {
    let mut h = end("- ");
    h.input_mut().events = vec![
        Event::Text("One".into()),
        Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        },
    ];
    h.run();
    assert_eq!(h.state().text, "- One\n- ");
}

#[test]
fn task_click_can_be_undone_in_the_document() {
    let mut h = end("- [ ] Ferry");
    h.get_by_role_and_label(Role::CheckBox, "Ferry").click();
    h.run();
    assert_eq!(h.state().text, "- [x] Ferry");
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, "- [ ] Ferry");
}

#[test]
fn selected_siblings_nest_together_and_round_trip() {
    let source = "- Parent\n- One\n- Two";
    let mut h = end(source);
    for _ in 0.."- One\n- Two".len() {
        h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
    }
    h.run();
    press(&mut h, Key::Tab);
    assert_eq!(h.state().text, "- Parent\n  - One\n  - Two");
    h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    h.run();
    assert_eq!(h.state().text, source);
    h.event(Event::Text("Replacement".into()));
    h.run();
    assert_eq!(h.state().text, "- Parent\nReplacement");
}

#[test]
fn no_list_commands_in_plain_paragraphs_and_no_indent_without_a_parent() {
    let mut h = end("Plain paragraph");
    press(&mut h, Key::Tab);
    assert!(
        !h.get_by_role_and_label(Role::MultilineTextInput, "Markdown")
            .is_focused()
    );
    assert_eq!(h.state().text, "Plain paragraph");
    let mut h = end("- First");
    press(&mut h, Key::Tab);
    assert_eq!(h.state().text, "- First");
    assert_eq!(h.state().changes, 0);
}

#[test]
fn start_a_sublist_from_a_fresh_item_and_keep_typing() {
    for (first, nested, next) in [
        ("- Parent", "  - ", "  - "),
        ("1. Parent", "   1. ", "   2. "),
        ("- [x] Parent", "  - [ ] ", "  - [ ] "),
    ] {
        let mut h = end(first);
        press(&mut h, Key::Enter);
        press(&mut h, Key::Tab);
        assert_eq!(h.state().text, format!("{first}\n{nested}"));
        h.event(Event::Text("Child".into()));
        h.run();
        press(&mut h, Key::Enter);
        assert_eq!(h.state().text, format!("{first}\n{nested}Child\n{next}"));
    }
}

fn before(source: &str, suffix: &str) -> Harness<'static, Note> {
    let mut h = end(source);
    for _ in suffix.chars() {
        h.key_press(Key::ArrowLeft);
    }
    h.run();
    h
}

#[test]
fn ordered_insert_realigns_descendants_and_undo_restores_the_document() {
    let tail = "\r\n9) B\r\n   1. C\r\n      - [ ] leaf\r\n10) D";
    let source = format!("8) Café{tail}");
    let mut h = before(&source, tail);
    press(&mut h, Key::Enter);
    assert_eq!(
        h.state().text,
        "8) Café\r\n9) \r\n10) B\r\n    1. C\r\n       - [ ] leaf\r\n11) D"
    );
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, source);
}

#[test]
fn delete_first_and_middle_preserves_start_and_other_lists() {
    for (prefix, removed) in [("", "4. A\n"), ("4. A\n", "5. B\n")] {
        let source = "4. A\n5. B\n6. C\n\nBreak\n\n1. X\n1. Y";
        let mut h = before(source, &source[prefix.len()..]);
        for _ in removed.chars() {
            h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
        }
        h.run();
        press(&mut h, Key::Backspace);
        let first = if prefix.is_empty() { "B" } else { "A" };
        assert_eq!(
            h.state().text,
            format!("4. {first}\n5. C\n\nBreak\n\n1. X\n1. Y")
        );
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
    }
}

#[test]
fn three_level_numbering_updates_both_sides_of_a_move() {
    let source = "3. A\n   1. B\n      1. Child\n   2. C\n   3. D\n4. E";
    let mut h = before(source, "\n   3. D\n4. E");
    press(&mut h, Key::Tab);
    assert_eq!(
        h.state().text,
        "3. A\n   1. B\n      1. Child\n      2. C\n   2. D\n4. E"
    );
    h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    h.run();
    assert_eq!(h.state().text, source);
    h.event(Event::Text("!".into()));
    h.run();
    assert_eq!(h.state().text, source.replace("C\n", "C!\n"));
}

#[test]
fn nested_delete_shrinks_marker_and_preserves_task_geometry() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let source = "1. Parent\n\n   8. First\n   9. Cut\n   10. Last\n       - [ ] Leaf\n2. End";
        let mut h = note(source, mode, scale);
        focus(&mut h);
        command(&mut h, Key::A);
        press(&mut h, Key::ArrowLeft);
        for _ in "1. Parent\n\n   8. First\n".chars() {
            h.key_press(Key::ArrowRight);
        }
        for _ in "   9. Cut\n".chars() {
            h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
        }
        h.run();
        let x = h
            .get_by_role_and_label(Role::CheckBox, "Leaf")
            .rect()
            .left();
        press(&mut h, Key::Delete);
        assert_eq!(
            h.state().text,
            "1. Parent\n\n   8. First\n   9. Last\n      - [ ] Leaf\n2. End"
        );
        assert_eq!(
            h.get_by_role_and_label(Role::CheckBox, "Leaf")
                .rect()
                .left(),
            x
        );
        h.check_accessibility();
    }
}

#[test]
fn paste_nested_items_then_undo_and_redo_preserve_literal_neighbors() {
    let source = "1. A\n   1. B\n   1. C\n2. D\n\n```\n1. X\n1. Y\n```";
    let mut h = before(source, source.strip_prefix("1. A\n   1. B").unwrap());
    h.event(Event::Paste("\n   1. λ\n   1. β".into()));
    h.run();
    let expected = source.replace("   1. C", "   2. λ\n   3. β\n   4. C");
    assert_eq!(h.state().text, expected);
    assert_eq!(h.state().changes, 1);
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, source);
    command(&mut h, Key::Y);
    assert_eq!(h.state().text, expected);
}

#[test]
fn first_child_deletion_and_promotion_keep_following_children_parseable() {
    let source = "1. A\n   1. B\n   2. C\n   3. D\n2. E";
    let mut h = before(source, "\n   2. C\n   3. D\n2. E");
    h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    h.run();
    assert_eq!(h.state().text, "1. A\n2. B\n   1. C\n   2. D\n3. E");
    let mut h = before(source, "   2. C\n   3. D\n2. E");
    for _ in "   1. B\n".chars() {
        h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
    }
    h.run();
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().text, "1. A\n   1. C\n   2. D\n2. E");
}

#[test]
fn source_deletions_and_live_prose_edits_leave_manual_numbers_alone() {
    let source = "1. A\n7. B\n9. C";
    let mut h = end(source);
    h.event(Event::Text("!".into()));
    h.run();
    assert_eq!(h.state().text, "1. A\n7. B\n9. C!");
    h.get_by_label("Edit source").click();
    h.run();
    for _ in "9. C!".chars() {
        h.key_press(Key::ArrowLeft);
    }
    for _ in "7. B\n".chars() {
        h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
    }
    h.run();
    press(&mut h, Key::Delete);
    assert_eq!(h.state().text, "1. A\n9. C!");
}

mod backspace;
mod boundaries;
mod continuation;
mod delete;
mod markers;
mod selection;
mod structures;

#[test]
fn batched_input_rebases_split_children() {
    for input in [Event::Text("λ".into()), Event::Paste("λ".into())] {
        let tail = "\n   - Kid\n     - Leaf\n10. B";
        let source = format!("9. A{tail}");
        let mut h = before(&source, tail);
        h.input_mut().events = vec![
            input,
            Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ];
        h.run();
        assert_eq!(
            h.state().text,
            "9. Aλ\n10. \n    - Kid\n      - Leaf\n11. B"
        );
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
    }
}

#[test]
fn commands_after_a_long_unicode_prefix_preserve_the_other_blocks() {
    let prefix = "A **café** on the canal.\n\n".repeat(180);
    let mut h = end(&format!("{prefix}9. Parent\n   1. First\n10. Next"));
    press(&mut h, Key::Tab);
    assert_eq!(
        h.state().text,
        format!("{prefix}9. Parent\n   1. First\n   2. Next")
    );
    press(&mut h, Key::Enter);
    assert_eq!(
        h.state().text,
        format!("{prefix}9. Parent\n   1. First\n   2. Next\n   3. ")
    );
    command(&mut h, Key::Z);
    assert_eq!(
        h.state().text,
        format!("{prefix}9. Parent\n   1. First\n   2. Next")
    );
}
