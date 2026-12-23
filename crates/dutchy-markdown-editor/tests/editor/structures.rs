use super::*;

fn check(source: &str, suffix: &str, key: Key, expected: &str) {
    let mut h = before(source, suffix);
    press(&mut h, key);
    assert_eq!(h.state().text, expected);
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, source);
}

#[test]
fn quoted_splits_preserve_prefix_and_numbering() {
    check("> - a\n> - b", "\n> - b", Key::Enter, "> - a\n> - \n> - b");
    check(
        "λ\n\n> > 9. A\n> >    - Kid\n> > 10. B\n\noutside",
        "\n> >    - Kid\n> > 10. B\n\noutside",
        Key::Enter,
        "λ\n\n> > 9. A\n> > 10. \n> >     - Kid\n> > 11. B\n\noutside",
    );
}

#[test]
fn quoted_nesting_and_continuation_keep_the_caret() {
    let mut h = before("> 1. A\n> 2. B\n> 3. C", "\n> 3. C");
    press(&mut h, Key::Tab);
    assert_eq!(h.state().text, "> 1. A\n>    1. B\n> 2. C");
    h.key_press_modifiers(Modifiers::SHIFT, Key::Enter);
    h.run();
    h.event(Event::Text("detail".into()));
    h.run();
    assert_eq!(h.state().text, "> 1. A\n>    1. B\n>       detail\n> 2. C");
    h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    h.run();
    assert_eq!(h.state().text, "> 1. A\n> 2. B\n>    detail\n> 3. C");
}

#[test]
fn lazy_lines_use_the_innermost_item() {
    check("- a\nlazy\n- b", "\n- b", Key::Enter, "- a\nlazy\n- \n- b");
    check(
        "1. A\n   1. B\nlazy\n   2. C\n2. D",
        "\n   2. C\n2. D",
        Key::Enter,
        "1. A\n   1. B\nlazy\n   2. \n   3. C\n2. D",
    );
    check("- A\n- B\nlazy", "", Key::Tab, "- A\n  - B\n  lazy");
    check("- a\nlazy", "lazy", Key::Backspace, "- a lazy");
}

#[test]
fn paragraph_joins_work_from_both_sides() {
    for (head, gap, tail, expected) in [
        ("- a", "\n\n  ", "second", "- a second"),
        (
            "1. A\r\n   1. B",
            "\r\n\r\n      ",
            "second\r\n   2. C\r\n2. D",
            "1. A\r\n   1. B second\r\n   2. C\r\n2. D",
        ),
    ] {
        let source = format!("{head}{gap}{tail}");
        check(&source, tail, Key::Backspace, expected);
        check(&source, &source[head.len()..], Key::Delete, expected);
    }
}

#[test]
fn loose_promotion_keeps_the_next_subtree_attached() {
    for (head, tail, expected) in [
        (
            "1. A\n   - ",
            "\n\n   - C\n\n2. D",
            "1. A\n2. \n   - C\n\n3. D",
        ),
        (
            "9. A\n   - ",
            "\n\n   - C\n     - Leaf\n\n10. D",
            "9. A\n10. \n    - C\n      - Leaf\n\n11. D",
        ),
    ] {
        check(&format!("{head}{tail}"), tail, Key::Enter, expected);
    }
}

#[test]
fn fences_and_outside_paragraphs_stay_literal() {
    check("```\n> - a\n```", "\n```", Key::Enter, "```\n> - a\n\n```");
    check("- a\n\nprose", "", Key::Enter, "- a\n\nprose\n");
}

#[test]
fn quote_only_separator_keeps_loose_children_together() {
    check(
        "> 9. A\n>    - \n>\n>    - Child\n>\n> 10. D",
        "\n>\n>    - Child\n>\n> 10. D",
        Key::Enter,
        "> 9. A\n> 10. \n>     - Child\n>\n> 11. D",
    );
}

#[test]
fn quoted_input_and_enter_in_one_frame_renumber_the_remaining_rows() {
    let source = "> 9. A\n>    - Kid\n> 10. D";
    let mut h = before(source, "\n>    - Kid\n> 10. D");
    h.input_mut().events = vec![
        Event::Text("λ".into()),
        Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        },
    ];
    h.run();
    assert_eq!(h.state().text, "> 9. Aλ\n> 10. \n>     - Kid\n> 11. D");
    command(&mut h, Key::Z);
    assert_eq!(h.state().text, source);
}

#[test]
fn lazy_lines_accept_soft_breaks_and_merges() {
    let mut h = end("- A\nlazy");
    h.key_press_modifiers(Modifiers::SHIFT, Key::Enter);
    h.run();
    assert_eq!(h.state().text, "- A\nlazy\n  ");
    check(
        "- A\nlazy\n- B",
        "\nlazy\n- B",
        Key::Delete,
        "- A lazy\n- B",
    );
    check(
        "> 1. A\n> 2. B\n> 3. C",
        "\n> 2. B\n> 3. C",
        Key::Delete,
        "> 1. A B\n> 2. C",
    );
}

#[test]
fn lazy_continuation_can_follow_a_second_paragraph() {
    check(
        "1. A\n\n   second\nlazy\n2. D",
        "\n2. D",
        Key::Enter,
        "1. A\n\n   second\nlazy\n2. \n3. D",
    );
}

#[test]
fn a_parent_paragraph_does_not_merge_into_its_child() {
    let source = "- Parent\n  - Child\n\n  detail";
    let mut h = before(source, "detail");
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().text, source);
    assert_eq!(h.state().changes, 0);
}
