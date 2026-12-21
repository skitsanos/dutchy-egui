use super::*;

fn toggled(source: &str, span: &str, keys: &[Key]) -> String {
    let mut h = pick(source, span);
    for key in keys {
        command(&mut h, *key);
    }
    h.state().text.clone()
}

#[test]
fn italic_and_bold_share_one_delimiter_run() {
    for (source, span, key, expected) in [
        ("**bold**", "bold", Key::I, "***bold***"),
        ("**bold**", "**bold**", Key::I, "***bold***"),
        ("***both***", "both", Key::I, "**both**"),
        ("***both***", "both", Key::B, "*both*"),
        ("*soft*", "soft", Key::B, "***soft***"),
        ("*soft*", "soft", Key::I, "soft"),
        ("**bold**", "**bold**", Key::B, "bold"),
        ("`a*b`", "a*b", Key::E, "a*b"),
    ] {
        assert_eq!(toggled(source, span, &[key]), expected, "{source} {key:?}");
    }
}

#[test]
fn both_emphases_toggle_off_in_either_order() {
    for keys in [
        [Key::B, Key::I, Key::I, Key::B],
        [Key::B, Key::I, Key::B, Key::I],
    ] {
        assert_eq!(toggled("Café λ", "Café", &keys), "Café λ");
    }
    assert_eq!(toggled("Café λ", "Café", &[Key::B, Key::I]), "***Café*** λ");
}

#[test]
fn surrounding_whitespace_stays_outside_the_markers() {
    assert_eq!(toggled("one two", "one ", &[Key::B]), "**one** two");
    assert_eq!(toggled("one two", " two", &[Key::I]), "one *two*");
    let mut h = pick("one two", "one ");
    command(&mut h, Key::B);
    command(&mut h, Key::B);
    assert_eq!(h.state().text, "one two");
}

#[test]
fn separate_spans_toggle_without_stranding_delimiters() {
    for (source, key, expected) in [
        ("**one** and **two**", Key::B, "one and two"),
        ("*Café* and *λ*", Key::I, "Café and λ"),
        (
            "**one** and **two** and **three**",
            Key::B,
            "one and two and three",
        ),
        ("**one and *two***", Key::B, "one and *two*"),
    ] {
        let mut h = pick(source, source);
        command(&mut h, key);
        assert_eq!(h.state().text, expected);
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
    }
}

#[test]
fn a_toggle_over_spans_of_the_other_kind_round_trips() {
    for (source, span, key, on) in [
        ("**a** x **b**", "**a** x **b**", Key::I, "***a** x **b***"),
        (
            "say **one** and **two** now",
            "**one** and **two**",
            Key::I,
            "say ***one** and **two*** now",
        ),
        ("*a* x *b*", "*a* x *b*", Key::B, "***a* x *b***"),
        ("a\n\nb", "a\n\nb", Key::B, "**a\n\nb**"),
    ] {
        let mut h = pick(source, span);
        command(&mut h, key);
        assert_eq!(h.state().text, on);
        command(&mut h, key);
        assert_eq!(h.state().text, source);
    }
}

#[test]
fn a_mixed_selection_becomes_one_span() {
    for (source, span, key, expected) in [
        ("*a* and **b**", "*a* and **b**", Key::I, "*a and **b***"),
        ("**a** and *b*", "**a** and *b*", Key::B, "**a and *b***"),
        ("**a** x", "**a** x", Key::B, "**a x**"),
        ("**a** x **b** y", "a** x **b** y", Key::B, "**a x b y**"),
        (
            "**Café** x *m* y",
            "**Café** x *m* y",
            Key::I,
            "***Café** x m y*",
        ),
        ("``a`` x `b`", "``a`` x `b`", Key::E, "a x b"),
    ] {
        let mut h = pick(source, span);
        command(&mut h, key);
        assert_eq!(h.state().text, expected, "{source} {key:?}");
        command(&mut h, Key::Z);
        assert_eq!(h.state().text, source);
    }
}
