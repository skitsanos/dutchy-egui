use super::*;

fn clipboard(h: &mut Harness<'_, Note>, event: Event) -> String {
    h.event(event);
    h.step();
    let mut copies = h
        .output()
        .platform_output
        .commands
        .iter()
        .filter_map(|command| {
            if let egui::OutputCommand::CopyText(text) = command {
                Some(text.clone())
            } else {
                None
            }
        });
    let text = copies.next().expect("clipboard output");
    assert!(copies.next().is_none());
    text
}

fn paste(h: &mut Harness<'_, Note>, text: &str) {
    h.event(Event::Paste(text.into()));
    h.run();
}

#[test]
fn copy_cut_and_paste_round_trip_a_nested_selection() {
    let source = "1. A\n   1. B\n      café\n      - leaf\n   2. C\n      note\n      - [x] Child\n   3. D\n2. E";
    let block = "   1. B\n      café\n      - leaf\n   2. C\n      note\n      - [x] Child";
    for reverse in [true, false] {
        let mut h = select(source, "fé\n      - leaf\n   2. C", reverse);
        assert_eq!(clipboard(&mut h, Event::Copy), block);
        assert_eq!(h.state().changes, 0);
        let cut = clipboard(&mut h, Event::Cut);
        assert_eq!(cut, block);
        h.run();
        assert_eq!(h.state().text, "1. A\n   1. D\n2. E");
        assert_eq!(h.state().changes, 1);
        paste(&mut h, &cut);
        assert_eq!(h.state().text, source);
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, "1. A\n   1. D\n2. E");
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
    }
}

#[test]
fn replace_selected_subtrees_and_adjust_indent_across_ten() {
    let source =
        "1. Parent\r\n\r\n   8) A\r\n   9) B\r\n   10) C\r\n       - remove\r\n   11) D\r\n2. End";
    let mut h = select(source, "B\r\n   10) C", true);
    paste(
        &mut h,
        "1) α\n   more\n2) β\n   - [x] child\n     detail\n3) γ\n",
    );
    let expected = "1. Parent\r\n\r\n   8) A\r\n   9) α\r\n      more\r\n   10) β\r\n       - [x] child\r\n         detail\r\n   11) γ\r\n   12) D\r\n2. End";
    assert_eq!(h.state().text, expected);
    assert_eq!(h.state().changes, 1);
    h.event(Event::Text("!".into()));
    h.run();
    assert_eq!(h.state().text, expected.replace("γ", "γ!"));
}

#[test]
fn paste_deep_items_after_a_parent_keeps_both_subtrees() {
    let mut h = before("1. A\n   - keep\n2. D", "\n   - keep\n2. D");
    paste(
        &mut h,
        "      7. B\n         - [x] leaf\n      8. C\n         note",
    );
    assert_eq!(
        h.state().text,
        "1. A\n   - keep\n2. B\n   - [x] leaf\n3. C\n   note\n4. D"
    );
}

#[test]
fn paste_into_empty_marker_reuses_it_and_renumbers_equal_size_replacements() {
    let mut h = end("- A\n  - ");
    paste(&mut h, "- [x] B\n  note\n- [ ] C");
    assert_eq!(h.state().text, "- A\n  - [x] B\n    note\n  - [ ] C");
    let mut h = select("4. A\n5. B\n6. C\n7. D", "B\n6. C\n", false);
    paste(&mut h, "9. X\n10. Y\n    note");
    assert_eq!(h.state().text, "4. A\n5. X\n6. Y\n   note\n7. D");
}

#[test]
fn copied_range_climbing_to_an_outer_sibling_keeps_both_levels() {
    let source = "1. A\n   1. B\n   2. C\n      detail\n2. D\n   1. child\n3. E";
    let mut h = select(source, "C\n      detail\n2. D", true);
    let block = clipboard(&mut h, Event::Copy);
    assert_eq!(block, "   2. C\n      detail\n2. D\n   1. child");
    let mut h = select("4. P\n   1. X\n5. Y\n6. Z", "X\n5. Y", false);
    paste(&mut h, &block);
    assert_eq!(
        h.state().text,
        "4. P\n   1. C\n      detail\n5. D\n   1. child\n6. Z"
    );
}

#[test]
fn ordinary_text_code_and_source_view_use_literal_clipboard_ranges() {
    for (source, span) in [
        ("- Alpha\n  detail\n- B", "ha\n  de"),
        ("- Alpha\n- B\n\nOutside", "ha\n- B\n\nOut"),
        ("```\n- Alpha\n- Beta\n```", "ha\n- Be"),
    ] {
        let mut h = select(source, span, true);
        assert_eq!(clipboard(&mut h, Event::Copy), span);
        assert_eq!(clipboard(&mut h, Event::Cut), span);
        h.run();
        assert_eq!(h.state().text, source.replace(span, ""));
    }
    let mut h = select("- A\n- B\n  - Child", "A\n- B", true);
    h.get_by_label("Edit source").click();
    h.run();
    assert_eq!(clipboard(&mut h, Event::Copy), "A\n- B");
    paste(&mut h, "- C\n- D");
    assert_eq!(h.state().text, "- - C\n- D\n  - Child");
}

#[test]
fn cut_respects_exclusive_end_and_pasted_tasks_stay_clickable() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = note("1. A\n2. B\n3. C\n4. D", mode, scale);
        focus(&mut h);
        command(&mut h, Key::A);
        press(&mut h, Key::ArrowRight);
        for _ in "4. D".chars() {
            h.key_press(Key::ArrowLeft);
        }
        for _ in "B\n3. C\n".chars() {
            h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
        }
        h.run();
        assert_eq!(clipboard(&mut h, Event::Cut), "2. B\n3. C");
        h.run();
        assert_eq!(h.state().text, "1. A\n2. D");
        paste(&mut h, "1. B\n   - [x] Child\n2. C");
        assert_eq!(h.state().text, "1. A\n2. B\n   - [x] Child\n3. C\n4. D");
        h.get_by_role_and_label(Role::CheckBox, "Child").click();
        h.run();
        assert!(h.state().text.contains("- [ ] Child"));
        h.check_accessibility();
    }
}

#[test]
fn pasting_directly_after_cut_recovers_the_removed_level() {
    for source in [
        "1. A\n   1. B\n   2. C\n2. D",
        "1. A\n   1. B\n   2. C",
        "1. A\n   1. B\n   2. C\n\nAfter",
        "1. A\n   1. B\n   2. C\n      - leaf\n2. D",
    ] {
        let mut h = select(source, "B\n   2. C", true);
        let cut = clipboard(&mut h, Event::Cut);
        h.run();
        paste(&mut h, &cut);
        assert_eq!(h.state().text, source);
    }
}

#[test]
fn moving_after_cut_uses_the_new_destination_and_renumbers_both_levels() {
    let mut h = select("1. A\n   1. B\n   2. C\n   3. D\n2. E", "B\n   2. C", true);
    let cut = clipboard(&mut h, Event::Cut);
    h.run();
    command(&mut h, Key::A);
    press(&mut h, Key::ArrowRight);
    paste(&mut h, &cut);
    assert_eq!(h.state().text, "1. A\n   1. D\n2. E\n3. B\n4. C");
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, "1. A\n   1. D\n2. E");
    command(&mut h, Key::Y);
    assert_eq!(h.state().text, "1. A\n   1. D\n2. E\n3. B\n4. C");
}

#[test]
fn plain_paste_and_paste_inside_a_label_stay_literal() {
    let mut h = select("- A\n- Beta\n- Charlie", "eta\n- Ch", true);
    paste(&mut h, "hi");
    assert_eq!(h.state().text, "- A\n- Bhiarlie");
    let mut h = before("- Alpha", "pha");
    paste(&mut h, "- B\n- C");
    assert_eq!(h.state().text, "- Al- B\n- Cpha");
}

#[test]
fn select_all_copies_source_after_repeated_selection_paint_and_undo() {
    let source = format!(
        "# Route\n\n{}\n\n1. Pier\n   - [ ] Bell\n2. Café",
        "Café **east**. ".repeat(2600)
    );
    for (mode, scale) in [(Mode::Light, 1.), (Mode::Dark, 1.5)] {
        let mut h = note(&source, mode, scale);
        focus(&mut h);
        command(&mut h, Key::A);
        h.run_steps(3);
        assert_eq!(clipboard(&mut h, Event::Copy), source);
        h.event(Event::Text("Replacement".into()));
        h.run();
        assert_eq!(h.state().text, "Replacement");
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
        command(&mut h, Key::A);
        assert_eq!(clipboard(&mut h, Event::Copy), source);
        h.check_accessibility();
    }
}

#[test]
fn cut_across_quotes_round_trips_the_exact_markdown() {
    let source = "> 8. A\n> 9. B\n>    - child\n>> 1. Café\n>>    detail\n>> 2. D";
    for reverse in [true, false] {
        let mut h = select(source, "B\n>    - child\n>> 1. Ca", reverse);
        let block = "> 9. B\n>    - child\n>> 1. Café\n>>    detail";
        assert_eq!(clipboard(&mut h, Event::Copy), block);
        assert_eq!(clipboard(&mut h, Event::Cut), block);
        h.run();
        assert_eq!(h.state().text, "> 8. A\n>> 1. D");
        paste(&mut h, block);
        assert_eq!(h.state().text, source);
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, "> 8. A\n>> 1. D");
    }
}

#[test]
fn paste_quoted_subtrees_at_another_list_boundary() {
    let mut h = before("> 1. A\n> 2. D", "D");
    paste(&mut h, "> 8. B\n>    - child\n> 9. C");
    assert_eq!(
        h.state().text,
        "> 1. A\n> 2. B\n>    - child\n> 3. C\n> 4. D"
    );
    let mut h = end("- End");
    paste(&mut h, "> - A\n>   - child\n>> - B");
    assert_eq!(h.state().text, "- End\n> - A\n>   - child\n>> - B");
    let mut h = select("> 1. A\n> 2. B\n\n1. C\n2. D", "B\n\n1. C", true);
    paste(&mut h, "- one\n- two");
    assert_eq!(h.state().text, "> 1. A\n> 2. one\n> 3. two\n1. D");
}

#[test]
fn quoted_paste_rebases_equal_size_replacements_and_nested_items() {
    let mut h = select("> 4. A\n> 5. B\n> 6. C\n> 7. D", "B\n> 6. C", false);
    paste(&mut h, "> 9. X\n> 10. Y\n>     note");
    assert_eq!(h.state().text, "> 4. A\n> 5. X\n> 6. Y\n>    note\n> 7. D");
    let mut h = end("> 1. A\n>    1. child");
    paste(&mut h, "> 8. B\n>    - leaf\n> 9. C");
    assert_eq!(
        h.state().text,
        "> 1. A\n>    1. child\n>    2. B\n>       - leaf\n>    3. C"
    );
}
