//! A moved or pasted item takes the marker of the list it joins.
use super::*;

fn out(h: &mut Harness<'_, Note>) {
    h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    h.run();
}

#[test]
fn promotion_adopts_the_parent_marker_and_keeps_the_list_whole() {
    for (source, caret, expected) in [
        (
            "1. a\n   - b\n   - c\n2. e",
            "b",
            "1. a\n2. b\n   - c\n3. e",
        ),
        (
            "- a\n  1. b\n  2. c\n  3. d\n- e",
            "b",
            "- a\n- b\n  1. c\n  2. d\n- e",
        ),
        ("- a\n  * b\n  * c\n- e", "b", "- a\n- b\n  * c\n- e"),
        (
            "1. a\n   1) b\n   2) c\n2. e",
            "b",
            "1. a\n2. b\n   1) c\n3. e",
        ),
        (
            "1. a\r\n   - [x] b\r\n   - [ ] c\r\n2. e",
            "b",
            "1. a\r\n2. [x] b\r\n   - [ ] c\r\n3. e",
        ),
        (
            "1. a\n   - b\n     1. c\n     2. d\n   - f\n2. e",
            "c",
            "1. a\n   - b\n   - c\n     1. d\n   - f\n2. e",
        ),
    ] {
        let at = source.find(caret).unwrap() + caret.len();
        let mut h = before(source, &source[at..]);
        out(&mut h);
        assert_eq!(h.state().text, expected);
        assert_eq!(h.state().changes, 1);
        h.event(Event::Text("!".into()));
        h.run();
        assert_eq!(
            h.state().text,
            expected.replacen(caret, &format!("{caret}!"), 1)
        );
        command(&mut h, Key::Z);
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
    }
}

#[test]
fn backspace_promotion_adopts_the_parent_marker() {
    let source = "1. a\n   - b\n   - c\n2. e";
    let mut h = before(source, "b\n   - c\n2. e");
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().text, "1. a\n2. b\n   - c\n3. e");
}

#[test]
fn promotion_under_a_wider_number_keeps_later_siblings_as_children() {
    for (source, expected) in [
        ("9. a\n   - b\n   - c\n10. e", "9. a\n10. b\n    - c\n11. e"),
        (
            "9. a\n   1. b\n   2. c\n      - k\n\n   3. d\n\n   para\n10. e",
            "9. a\n10. b\n    1. c\n       - k\n\n    2. d\n\n    para\n11. e",
        ),
        (
            "9. a\n   1. x\n   2. b\n   3. c\n   - m\n10. e",
            "9. a\n   1. x\n10. b\n    1. c\n    - m\n11. e",
        ),
        (
            "99. a\n    - b\n    - c\n      more",
            "99. a\n100. b\n     - c\n       more",
        ),
    ] {
        let at = source.find('b').unwrap() + 1;
        let mut h = before(source, &source[at..]);
        out(&mut h);
        assert_eq!(h.state().text, expected);
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
    }
}

#[test]
fn selected_siblings_adopt_the_destination_marker_together() {
    for reverse in [false, true] {
        let source = "9. a\n   - b\n   - c\n   - d\n10. e";
        let mut h = selection::select(source, "b\n   - c", reverse);
        out(&mut h);
        assert_eq!(h.state().text, "9. a\n10. b\n11. c\n    - d\n12. e");
        h.event(Event::Text("x".into()));
        h.run();
        assert_eq!(h.state().text, "9. a\n10. x\n    - d\n11. e");
    }
}

#[test]
fn nesting_joins_the_existing_children() {
    for (source, caret, expected) in [
        ("- a\n  1. x\n- b\n- c", "b", "- a\n  1. x\n  2. b\n- c"),
        (
            "1. a\n   - x\n2. b\n3. c",
            "b",
            "1. a\n   - x\n   - b\n2. c",
        ),
        ("1. a\n2. b\n3. c", "b", "1. a\n   1. b\n2. c"),
        ("- a\n+ b", "b", "- a\n  + b"),
    ] {
        let at = source.find(caret).unwrap() + caret.len();
        let mut h = before(source, &source[at..]);
        press(&mut h, Key::Tab);
        assert_eq!(h.state().text, expected);
    }
    let mut h = selection::select("- a\n  1. x\n- b\n- c\n- d", "b\n- c", false);
    press(&mut h, Key::Tab);
    assert_eq!(h.state().text, "- a\n  1. x\n  2. b\n  3. c\n- d");
}

#[test]
fn pasted_items_adopt_the_target_marker() {
    for (source, caret, block, expected) in [
        ("1. x\n2. y", "x", "- a\n- b", "1. x\n2. a\n3. b\n4. y"),
        ("- x\n- y", "x", "1. a\n2. b", "- x\n- a\n- b\n- y"),
        ("- x\n- y", "x", "* a\n* b", "- x\n- a\n- b\n- y"),
        (
            "1. x\n2. y",
            "x",
            "- [ ] a\n  - kid\n- [x] b",
            "1. x\n2. [ ] a\n   - kid\n3. [x] b\n4. y",
        ),
        (
            "1. x\n   - k\n2. y",
            "k",
            "1. a\n2. b",
            "1. x\n   - k\n   - a\n   - b\n2. y",
        ),
    ] {
        let at = source.find(caret).unwrap() + caret.len();
        let mut h = before(source, &source[at..]);
        h.event(Event::Paste(block.into()));
        h.run();
        assert_eq!(h.state().text, expected);
        assert_eq!(h.state().changes, 1);
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
    }
    let mut h = before("1. x\n2. y", "1. x\n2. y");
    h.event(Event::Paste("- a\n- b".into()));
    h.run();
    assert_eq!(h.state().text, "1. a\n2. b\n3. x\n4. y");
}

#[test]
fn empty_promotion_rebases_following_children() {
    for (head, tail, expected) in [
        (
            "9. A\n   - ",
            "\n   - C\n10. D",
            "9. A\n10. \n    - C\n11. D",
        ),
        (
            "- A\n\n  9. B\n     - ",
            "\n     - C\n       detail\n  10. D",
            "- A\n\n  9. B\n  10. \n      - C\n        detail\n  11. D",
        ),
    ] {
        let source = format!("{head}{tail}");
        let mut h = before(&source, tail);
        press(&mut h, Key::Enter);
        assert_eq!(h.state().text, expected);
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
    }
}

// The parser reports a tab-indented item from the line before it.
#[test]
fn a_tab_indented_item_promotes_under_its_real_parent() {
    for (head, expected) in [
        ("- s\n  1. k\n\t- ", "- s\n  1. k\n- "),
        ("* s\n   1. k\n\t- ", "* s\n   1. k\n* "),
        ("- s\n   1. k\n\t1. ", "- s\n   1. k\n- "),
    ] {
        let mut h = end(head);
        press(&mut h, Key::Enter);
        assert_eq!(h.state().text, expected);
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, head);

        let source = format!("{head}x\n\t- more");
        let moved = format!("{expected}x\n\t- more");
        let mut h = before(&source, "\n\t- more");
        out(&mut h);
        assert_eq!(h.state().text, moved);
        let mut h = before(&source, "x\n\t- more");
        press(&mut h, Key::Backspace);
        assert_eq!(h.state().text, moved);
    }
}
