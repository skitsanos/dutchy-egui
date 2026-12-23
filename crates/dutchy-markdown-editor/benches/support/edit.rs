use super::{Event, Key, Lab, Modifiers, egui, mixed, ms};
use egui::text::{CCursor, CCursorRange};

pub fn run() {
    println!("case bytes caret typing backspace select_all tab accesskit enter (ms)");
    for case in mixed::CASES {
        let mut lab = Lab::new(200);
        lab.text = mixed::sample(case);
        let original = lab.text.clone();
        let id = egui::Id::unique("bench").with("document");
        lab.ctx.memory_mut(|m| m.request_focus(id));
        lab.frame(vec![]);
        let middle = lab.text.ceil_char_boundary(lab.text.len() / 2);
        let at = middle + lab.text[middle..].find("Café").unwrap() + 1;
        state_at(&mut lab, id, at);
        let arrow = |i| {
            key(
                if i % 2 == 0 {
                    Key::ArrowRight
                } else {
                    Key::ArrowLeft
                },
                Modifiers::NONE,
            )
        };
        let mut times = (0..11).map(|i| lab.frame(arrow(i))).collect::<Vec<_>>();
        times.sort_unstable();
        let caret = ms(times[5]);
        let typing = lab.median(&[Event::Text("x".into())]);
        assert_eq!(&lab.text[at + 1..at + 12], "xxxxxxxxxxx");
        let delete = lab.median(&key(Key::Backspace, Modifiers::NONE));
        assert_eq!(lab.text, original);
        lab.ctx.enable_accesskit();
        let access = ms(lab.frame(vec![]));
        lab.ctx.disable_accesskit();
        let select = ms(lab.frame(key(Key::A, Modifiers::COMMAND)));
        lab.frame(key(Key::ArrowLeft, Modifiers::NONE));
        let tab = ms(lab.frame(key(Key::Tab, Modifiers::NONE)));
        let mut structural = Lab::new(200);
        structural.text = original.clone();
        structural.ctx.memory_mut(|m| m.request_focus(id));
        structural.frame(vec![]);
        state_at(&mut structural, id, at);
        let enter = ms(structural.frame(key(Key::Enter, Modifiers::NONE)));
        assert_ne!(structural.text, original);
        println!(
            "{case} {} {caret:.3} {typing:.3} {delete:.3} {select:.3} {tab:.3} {access:.3} {enter:.3}",
            original.len()
        );
    }
}

fn key(key: Key, modifiers: Modifiers) -> Vec<Event> {
    [true, false]
        .map(|pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        })
        .to_vec()
}

fn state_at(lab: &mut Lab, id: egui::Id, at: usize) {
    let mut state = egui::TextEdit::load_state(&lab.ctx, id).unwrap();
    state
        .cursor
        .set_char_range(Some(CCursorRange::one(CCursor::new(
            lab.text[..at].chars().count(),
        ))));
    state.store(&lab.ctx, id);
    lab.scroll = lab.height * 0.5;
    lab.frame(vec![]);
    lab.frame(vec![]);
}

// No preceding typing, accessibility toggle or selection in either editor.
pub fn isolated() {
    println!("case select_first select_repeat selected_idle enter_first enter_repeat (ms)");
    for case in mixed::CASES {
        let original = mixed::sample(case);
        let id = egui::Id::unique("bench").with("document");
        let middle = original.ceil_char_boundary(original.len() / 2);
        let at = middle + original[middle..].find("Café").unwrap() + 1;
        let fresh = || {
            let mut lab = Lab::new(200);
            lab.text = original.clone();
            lab.ctx.memory_mut(|m| m.request_focus(id));
            lab.frame(vec![]);
            state_at(&mut lab, id, at);
            lab
        };
        let mut select = fresh();
        let mut enter = fresh();
        let mut selections = Vec::new();
        let mut splits = Vec::new();
        let mut idle = Vec::new();
        for _ in 0..6 {
            selections.push(select.frame(key(Key::A, Modifiers::COMMAND)));
            let cursor = egui::TextEdit::load_state(&select.ctx, id)
                .unwrap()
                .cursor
                .char_range()
                .unwrap();
            assert_eq!(
                cursor.as_sorted_char_range().end.0,
                original.chars().count()
            );
            idle.push(select.frame(vec![]));
            state_at(&mut select, id, at);
            splits.push(enter.frame(key(Key::Enter, Modifiers::NONE)));
            assert!(enter.text[at..].starts_with('\n'));
            enter.frame(key(Key::Z, Modifiers::COMMAND));
            assert_eq!(enter.text, original);
            state_at(&mut enter, id, at);
        }
        let first_select = ms(selections.remove(0));
        let first_enter = ms(splits.remove(0));
        selections.sort_unstable();
        splits.sort_unstable();
        idle.sort_unstable();
        println!(
            "{case} {first_select:.3} {:.3} {:.3} {first_enter:.3} {:.3}",
            ms(selections[2]),
            ms(idle[3]),
            ms(splits[2])
        );
    }
}

// Every case includes a task and two numbered siblings. The list-heavy
// sample exercises the long suffix. The other three exercise a short tail.
pub fn nested() {
    println!("case operation first repeat (ms)");
    for case in mixed::CASES {
        let text = mixed::sample(case);
        let middle = text.ceil_char_boundary(text.len() / 2);
        let find = |s: &str| middle + text[middle..].find(s).unwrap();
        let word = find("Café") + 1;
        let task = find("Bell") + 2;
        let (start, end) = if case == "list" {
            (word, find("1901. Café") + 7)
        } else {
            (find("Check") + 1, find("Save") + 2)
        };
        if case == "list" {
            measure_range(&text, case, "children", task, find("Bell 1900") + 2);
            measure_range(&text, case, "wide", word, find("1939. Café") + 7);
        }
        for (op, a, b) in [
            ("nested", task, task),
            ("selected", start, end),
            ("word", word, word + 2),
        ] {
            measure_range(&text, case, op, a, b);
        }
    }
}

fn measure_range(text: &str, case: &str, op: &str, a: usize, b: usize) {
    let id = egui::Id::unique("bench").with("document");
    let mut lab = Lab::new(200);
    lab.text = text.to_owned();
    lab.ctx.memory_mut(|m| m.request_focus(id));
    lab.frame(vec![]);
    let cursor = |at| CCursor::new(text[..at].chars().count());
    let mut times = vec![];
    for _ in 0..6 {
        let mut state = egui::TextEdit::load_state(&lab.ctx, id).unwrap();
        state
            .cursor
            .set_char_range(Some(CCursorRange::two(cursor(a), cursor(b))));
        state.store(&lab.ctx, id);
        lab.scroll = lab.height * a as f32 / text.len() as f32;
        lab.frame(vec![]);
        lab.frame(vec![]);
        times.push(lab.frame(key(Key::Enter, Modifiers::NONE)));
        match op {
            "children" => assert!(lab.text.contains(
                "\n      - [ ] \n1899. Café trip\n      Stop here\n      - [ ] Bell 1901"
            )),
            "wide" => assert!(
                lab.text
                    .contains("\n1899. \n1900. Café trip\n      Stop here\n      - [ ] Bell 1940")
            ),
            "nested" => assert!(lab.text[a..].starts_with(if case == "list" {
                "\n      - [ ] ll"
            } else {
                "\n   - [ ] ll"
            })),
            "selected" if case == "list" => assert!(
                lab.text
                    .contains("\n1899. \n1900. Café trip\n      Stop here\n      - [ ] Bell 1902")
            ),
            "selected" => assert!(lab.text.contains("\n1. \n\n| Stop")),
            "word" if case == "list" => assert!(lab.text[a..].starts_with("\n1900. é trip")),
            _ => assert!(lab.text[a..].starts_with("\né")),
        }
        lab.frame(key(Key::Z, Modifiers::COMMAND));
        assert!(lab.text == text);
    }
    let first = times.remove(0);
    times.sort_unstable();
    println!("{case} {op} {:.3} {:.3}", ms(first), ms(times[2]));
}
