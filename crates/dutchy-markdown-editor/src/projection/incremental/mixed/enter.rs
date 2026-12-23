use super::*;
use crate::lists::PARSED;
use egui::text::{CCursor, CCursorRange};

#[test]
fn enter_bounds_parser_work_in_mixed_notes() {
    for case in fixtures::CASES {
        check(case, "caret");
    }
}

#[test]
fn nested_and_selected_enter_reuse_the_index() {
    for case in fixtures::CASES {
        for op in ["nested", "selected", "word"] {
            check(case, op);
        }
    }
}

#[test]
fn child_first_and_cross_slice_selections_keep_numbering() {
    check("list", "children");
    check("list", "wide");
}

fn check(case: &str, op: &str) {
    let ctx = context();
    let mut editor = crate::MarkdownEditor::new("split");
    let mut text = fixtures::sample(case);
    let middle = text.ceil_char_boundary(text.len() / 2);
    let find = |s: &str| middle + text[middle..].find(s).unwrap();
    let word = find("Café") + 1;
    let (at, end) = match op {
        "wide" => (word, find("1939. Café") + 7),
        "children" => (find("Bell") + 2, find("Bell 1900") + 2),
        "nested" => (find("Bell") + 2, find("Bell") + 2),
        "selected" if case == "list" => (word, find("1901. Café") + 7),
        "selected" => (find("Check") + 1, find("Save") + 2),
        "word" => (word, word + 2),
        _ => (word, word),
    };
    let id = egui::Id::unique("split").with("document");
    ctx.memory_mut(|m| m.request_focus(id));
    frame(&ctx, |ui| {
        editor.show(ui, &mut text);
    });
    let mut state = egui::TextEdit::load_state(&ctx, id).unwrap();
    let cursor = |i| CCursor::new(text[..i].chars().count());
    state
        .cursor
        .set_char_range(Some(CCursorRange::two(cursor(end), cursor(at))));
    state.store(&ctx, id);
    frame(&ctx, |ui| {
        editor.show(ui, &mut text);
    });
    PARSED.set(0);
    frame(&ctx, |ui| {
        ui.input_mut(|input| {
            input.events.push(egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            })
        });
        editor.show(ui, &mut text);
    });
    verify_edit(case, op, &text, at);
    frame(&ctx, |ui| {
        editor.show(ui, &mut text);
    });
    let bytes = PARSED.get();
    assert!(bytes < text.len(), "{case} {op} parsed {bytes} bytes");
    let p = editor.projection.as_ref().unwrap();
    let View::Live { caret } = p.view else {
        panic!()
    };
    let full = Document::parse(&text, caret);
    assert!(
        p.tasks
            .iter()
            .map(|t| t.offset)
            .eq(full.tasks.iter().copied())
    );
    let held = p.flow.as_ref().unwrap();
    held.check_document(&full);
    for part in p.parts.iter().filter(|p| p.rendered.estimated) {
        let g = &part.rendered.galley;
        assert_eq!(g.job.text, text[part.range.clone()]);
        for (row, line) in g.rows.iter().zip(g.job.text.split('\n')) {
            assert!(row.glyphs.iter().map(|g| g.chr).eq(line.chars()));
        }
    }
}

fn verify_edit(case: &str, op: &str, text: &str, at: usize) {
    match op {
        "wide" => assert!(
            text.contains("\n1899. \n1900. Café trip\n      Stop here\n      - [ ] Bell 1940")
        ),
        "children" => {
            assert!(text.contains(
                "\n      - [ ] \n1899. Café trip\n      Stop here\n      - [ ] Bell 1901"
            ))
        }
        "selected" if case == "list" => assert!(
            text.contains("\n1899. \n1900. Café trip\n      Stop here\n      - [ ] Bell 1902")
        ),
        "selected" => assert!(text.contains("\n1. \n\n| Stop")),
        "nested" => assert!(text[at..].starts_with(if case == "list" {
            "\n      - [ ] ll"
        } else {
            "\n   - [ ] ll"
        })),
        "word" if case == "list" => assert!(text[at..].starts_with("\n1900. é trip")),
        "word" => assert!(text[at..].starts_with("\né")),
        _ if case == "list" => {
            assert!(text[at..].starts_with(
                "\n1900. afé trip\n      Stop here\n      - [ ] Bell 1899\n1901. Café"
            ))
        }
        _ => assert!(text[at..].starts_with('\n')),
    }
}
