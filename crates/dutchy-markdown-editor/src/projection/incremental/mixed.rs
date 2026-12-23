use super::*;

#[path = "../../../benches/support/mixed.rs"]
mod fixtures;

#[test]
fn mixed_blocks_bound_measurement_on_open_resize_and_jump() {
    frame(&context(), |ui| {
        for case in fixtures::CASES {
            let text = fixtures::sample(case);
            let mut slot = None;
            let palette = Theme::default().palette;
            let mut y = 0.;
            for width in [600., 350., 350., 350.] {
                let mut child = ui.new_child(
                    egui::UiBuilder::new().max_rect(ui.max_rect().translate(egui::vec2(0., -y))),
                );
                child.set_clip_rect(ui.clip_rect());
                let p = Projection::of(&mut slot, &text, LIVE, palette, &child, width);
                let bytes: usize = p
                    .parts
                    .iter()
                    .filter(|part| !part.rendered.estimated)
                    .map(|part| part.range.len())
                    .sum();
                assert!(bytes < 20000, "{case} shaped {bytes} bytes");
                assert_eq!(p.galley.end().index.0, text.chars().count());
                assert_eq!(
                    p.galley.rows.iter().filter(|r| r.ends_with_newline).count(),
                    text.matches('\n').count()
                );
                assert!(p.galley.rows.iter().any(
                    |r| (y..y + 720.).contains(&r.pos.y) && !r.visuals.mesh.vertices.is_empty()
                ));
                assert_eq!(p.tasks.last().unwrap().offset, text.rfind("[ ]").unwrap());
                y = if width == 600. {
                    0.
                } else if y == 0. {
                    p.galley.rect.height() * 0.5
                } else {
                    p.galley.rect.height() - 720.
                };
            }
        }
    });
}

#[test]
fn mixed_slices_keep_continuations_tasks_links_and_table_columns_after_edits() {
    for (mode, scale) in [(Mode::Light, 1.), (Mode::Dark, 1.5)] {
        let ctx = context();
        ctx.set_pixels_per_point(scale);
        frame(&ctx, |ui| {
            let palette = Theme::new(Accent::Orange, mode).palette;
            let mut slot = None;
            let mut text = format!(
                "# Pier\n\n{}\n| Stop | Time |\n| :--- | ---: |\n{}\n```md\n- [ ] literal\n```\n\n[Home](notes://ferry)",
                (1..=700)
                    .map(|i| {
                        let pad = " ".repeat(i.to_string().len() + 2);
                        format!("{i}. Café trip\n{pad}Stop here\n{pad}- [ ] Bell {i}\n")
                    })
                    .collect::<String>(),
                "| Café | **08:15** |\n".repeat(300)
            );
            for edit in ["", "été "] {
                let at = text.find("Bell 400").unwrap();
                text.insert_str(at, edit);
                let view = View::Live { caret: Some(at) };
                let p = Projection::of(&mut slot, &text, view, palette, ui, 480.);
                assert!(p.tasks.iter().any(|t| t.offset == at - 4));
                let line = text[..at].rfind("Stop here").unwrap();
                let p =
                    Projection::in_window(&mut slot, &text, view, palette, ui, 480., Window::all());
                assert_eq!(p.list_line(&text, text[..line].chars().count()), Some(true));
                assert_eq!(p.tasks.len(), 700);
                check_full(ui, p);
                let full = Rendered::new(&text, view, palette, ui, 480.);
                for (row, expected) in p.galley.rows.iter().zip(&full.galley.rows) {
                    assert!(
                        row.glyphs
                            .iter()
                            .map(|g| g.pos.x)
                            .eq(expected.glyphs.iter().map(|g| g.pos.x))
                    );
                }
            }
        });
    }
}

#[test]
fn moving_and_editing_inside_words_keeps_distant_slices() {
    frame(&context(), |ui| {
        for case in fixtures::CASES {
            let mut text = fixtures::sample(case);
            let mut slot = None;
            let palette = Theme::default().palette;
            let middle = text.ceil_char_boundary(text.len() / 2);
            let at = middle + text[middle..].find("Café").unwrap() + 1;
            let live = |pos| View::Live { caret: Some(pos) };
            let p = Projection::of(&mut slot, &text, live(at), palette, ui, 510.);
            let first = p.parts[0].rendered.clone();
            let last = p.parts.last().unwrap().rendered.clone();
            let held = p.galley.clone();
            let p = Projection::of(&mut slot, &text, live(at + 1), palette, ui, 510.);
            assert!(
                Arc::ptr_eq(&held, &p.galley),
                "{case} rebuilt on caret motion"
            );
            for insert in [true, false] {
                if insert {
                    text.insert(at, 'λ');
                } else {
                    text.remove(at);
                }
                let caret = at + if insert { 2 } else { 0 };
                let p = Projection::of(&mut slot, &text, live(caret), palette, ui, 510.);
                assert!(
                    Arc::ptr_eq(&first, &p.parts[0].rendered),
                    "{case} lost prefix"
                );
                assert!(
                    Arc::ptr_eq(&last, &p.parts.last().unwrap().rendered),
                    "{case} lost suffix"
                );
                assert_eq!(p.galley.end().index.0, text.chars().count());
                assert_eq!(p.tasks.last().unwrap().offset, text.rfind("[ ]").unwrap());
                assert_eq!(p.galley.text().contains("Cλafé"), insert);
            }
        }
    });
}

#[test]
fn shared_parse_reveals_both_ends_and_rechecks_reference_targets() {
    frame(&context(), |ui| {
        let mut slot = None;
        let palette = Theme::default().palette;
        let mut text = format!(
            "Start **{}finish**.\n\n- first\n- [ ] second\n\n[home][id]\n\n[id]: notes://old",
            "word ".repeat(7200)
        );
        for target in ["old", "new"] {
            text = text.replace("notes://old", &format!("notes://{target}"));
            for caret in [
                text.find("finish"),
                text.find("- first"),
                text.find("home"),
                None,
            ] {
                let p = Projection::of(&mut slot, &text, View::Live { caret }, palette, ui, 480.);
                assert_eq!(
                    p.links_at(text.find("home").unwrap())[0].href,
                    format!("notes://{target}")
                );
                let full = Document::parse(&text, caret);
                for part in p.parts.iter().filter(|p| !p.rendered.estimated) {
                    let expected = full.range_job(&text, part.range.clone(), palette, Some(ui));
                    assert_eq!(part.rendered.galley.text(), expected.text);
                }
            }
        }
    });
}

#[test]
fn shifted_markers_and_continuation_indents_match_a_fresh_parse() {
    frame(&context(), |ui| {
        let mut slot = None;
        let palette = Theme::default().palette;
        let mut text = format!(
            "First **crossing**\n\n{}\n\n[Home](notes://ferry)\n\nLast",
            "1. Café\n   detail\n   - [ ] Bell\n".repeat(1100)
        );
        Projection::of(&mut slot, &text, LIVE, palette, ui, 480.);
        for step in 0..3 {
            let at = if step == 0 {
                text.find("cross").unwrap() + 2
            } else {
                text.trim_end_matches('λ').len()
            };
            if step == 2 {
                text.pop();
            } else {
                text.insert(at, 'λ');
            }
            let view = View::Live {
                caret: Some((at + 2).min(text.len())),
            };
            let p = Projection::in_window(&mut slot, &text, view, palette, ui, 480., Window::all());
            check_full(ui, p);
        }
        let at = text.find("Café").unwrap() + 1;
        text.insert(at, 'λ');
        let p = Projection::in_window(&mut slot, &text, LIVE, palette, ui, 480., Window::all());
        check_full(ui, p);
    });
}

#[test]
fn enter_reuses_offscreen_logical_rows_but_reparses_changed_syntax() {
    frame(&context(), |ui| {
        let palette = Theme::default().palette;
        for case in fixtures::CASES {
            let mut slot = None;
            let mut text = fixtures::sample(case);
            let middle = text.ceil_char_boundary(text.len() / 2);
            let at = middle + text[middle..].find("Café").unwrap() + 1;
            let view = View::Live { caret: Some(at) };
            let p = Projection::of(&mut slot, &text, view, palette, ui, 510.);
            let estimates: Vec<_> = p
                .parts
                .iter()
                .filter(|p| p.rendered.estimated)
                .map(|p| p.rendered.clone())
                .collect();
            text.insert_str(at, if case == "list" { "\n1234. " } else { "\n" });
            let p = Projection::of(&mut slot, &text, view, palette, ui, 510.);
            let reused = p
                .parts
                .iter()
                .filter(|p| estimates.iter().any(|e| Arc::ptr_eq(e, &p.rendered)))
                .count();
            assert!(
                reused > estimates.len() / 2,
                "{case} reused {reused} of {}",
                estimates.len()
            );
            assert_eq!(p.galley.end().index.0, text.chars().count());
            let doc = Document::parse(&text, Some(at));
            assert!(
                p.tasks
                    .iter()
                    .map(|t| t.offset)
                    .eq(doc.tasks.iter().copied())
            );
            for part in p.parts.iter().filter(|p| !p.rendered.estimated) {
                let mut expected = doc.range_job(&text, part.range.clone(), palette, Some(ui));
                expected.wrap.max_width = p.width;
                assert_eq!(*part.rendered.galley.job, expected);
            }
        }
    });
}

#[test]
fn selection_can_paint_estimates_without_copying_their_glyphs() {
    frame(&context(), |ui| {
        let text = fixtures::sample("list");
        let mut slot = None;
        let palette = Theme::default().palette;
        Projection::of(&mut slot, &text, LIVE, palette, ui, 510.);
        let p = slot.as_mut().unwrap();
        let mut galley = p.take_rows();
        let before = galley.rows[500].glyphs.as_ptr();
        let selection = egui::text::CCursorRange::select_all(&galley);
        egui::text_selection::visuals::paint_text_selection(
            &mut galley,
            ui.visuals(),
            &selection,
            None,
        );
        assert_eq!(before, galley.rows[500].glyphs.as_ptr());
        assert!(!galley.rows[500].visuals.mesh.vertices.is_empty());
        p.restore_rows(&mut galley);
        assert!(p.galley.rows[500].visuals.mesh.vertices.is_empty());
        assert_eq!(p.galley.end().index.0, text.chars().count());
    });
}

mod enter;
