use super::*;

const DOC: &str =
    "1. A\n2. Bé\n   - child\n> 9. C\n>    detail\n>    - [x] kid\n> 10. D\n>     - child\n> 11. E";
const SPAN: &str = "é\n   - child\n> 9. C";
const TAIL: &str = "> 9. D\n>    - child\n> 10. E";

#[test]
fn replace_or_remove_across_quote_keeps_the_surviving_subtree() {
    for reverse in [true, false] {
        for (key, head) in [
            (Key::Enter, "1. A\n2. \n"),
            (Key::Backspace, "1. A\n"),
            (Key::Delete, "1. A\n"),
        ] {
            let mut h = selection::select(DOC, SPAN, reverse);
            press(&mut h, key);
            assert_eq!(h.state().text, format!("{head}{TAIL}"));
            command(&mut h, Key::Z);
            assert_eq!(h.state().text, DOC);
        }
        let mut h = selection::select(DOC, SPAN, reverse);
        h.key_press_modifiers(Modifiers::SHIFT, Key::Enter);
        h.run();
        h.event(Event::Text("note".into()));
        h.run();
        assert_eq!(h.state().text, format!("1. A\n   note\n{TAIL}"));
    }
}

#[test]
fn depth_changes_and_unquoted_return_keep_separate_numbering() {
    let source = "> 1. A\r\n> 2. B\r\n>> 1. C\r\n>>    - leaf\r\n1. D\r\n2. E";
    let mut h = selection::select(source, "B\r\n>> 1. C\r\n>>    - leaf\r\n1. D", true);
    press(&mut h, Key::Enter);
    h.event(Event::Text("λ".into()));
    h.run();
    assert_eq!(h.state().text, "> 1. A\r\n> 2. λ\r\n1. E");
}

#[test]
fn equivalent_prefixes_share_numbering_and_keep_their_spelling() {
    let source = ">> 9. A\n> > 10. B\n>> 11. C";
    let mut h = before(source, "\n> > 10. B\n>> 11. C");
    press(&mut h, Key::Enter);
    assert_eq!(h.state().text, ">> 9. A\n>> 10. \n> > 11. B\n>> 12. C");
}

#[test]
fn tab_changes_only_items_with_a_local_parent() {
    let mut h = selection::select(DOC, SPAN, true);
    press(&mut h, Key::Tab);
    assert_eq!(
        h.state().text,
        DOC.replace("2. Bé\n   - child", "   1. Bé\n      - child")
    );
    h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    h.run();
    assert_eq!(h.state().text, DOC);
}

#[test]
fn delete_merges_at_quote_edge_without_leaking_markup() {
    let mut h = before("1. A\n> 9. B\n> 10. C", "\n> 9. B\n> 10. C");
    press(&mut h, Key::Delete);
    assert_eq!(h.state().text, "1. A B\n> 9. C");
}

#[test]
fn merge_into_quoted_child_realigns_descendants_and_renumbers_outside() {
    let tail = "\n10. B\n    detail\n    1. kid\n11. C";
    let mut h = before(&format!("> 1. P\n>    1. A{tail}"), tail);
    press(&mut h, Key::Delete);
    assert_eq!(
        h.state().text,
        "> 1. P\n>    1. A B\n>       detail\n>       1. kid\n10. C"
    );
}

#[test]
fn move_respects_depth_and_retains_mixed_selection() {
    let mut h = before(">> 1. A\n> > 2. B\n>> 3. C", "B\n>> 3. C");
    h.key_press_modifiers(Modifiers::ALT, Key::ArrowUp);
    h.run();
    assert_eq!(h.state().text, ">> 1. B\n> > 2. A\n>> 3. C");
    let mut h = selection::select(DOC, SPAN, false);
    h.key_press_modifiers(Modifiers::ALT, Key::ArrowUp);
    h.run();
    assert_eq!(h.state().text, DOC);
    press(&mut h, Key::Delete);
    h.event(Event::Text("new ".into()));
    h.run();
    assert_eq!(
        h.state().text,
        format!("1. A\n{}", TAIL.replace("D", "new D"))
    );
}

#[test]
fn selection_ending_at_next_quote_is_exclusive() {
    let mut h = selection::select("> 1. A\n> 2. B\n1. C", "A\n> 2. B\n", false);
    press(&mut h, Key::Delete);
    assert_eq!(h.state().text, "1. C");
}

#[test]
fn quote_like_code_and_prose_keep_literal_edits() {
    for source in ["```\n> - Alpha\n- Beta\n```", "> - Alpha\nBeta"] {
        let span = if source.contains("```") {
            "pha\n- Be"
        } else {
            "pha\nBe"
        };
        let mut h = selection::select(source, span, true);
        press(&mut h, Key::Delete);
        assert_eq!(h.state().text, source.replace(span, ""));
    }
}

#[test]
fn replacing_a_quote_joins_outer_siblings_and_preserves_child_width() {
    let source = "9. Alpha\n10. Bravo\n> 1. Charlie\n1. Delta\n   1. child\n2. Echo";
    let mut h = selection::select(source, "Bravo\n> 1. Charlie", false);
    press(&mut h, Key::Delete);
    assert_eq!(
        h.state().text,
        "9. Alpha\n10. Delta\n    1. child\n11. Echo"
    );
}
