use super::*;
use dutchy_egui::{Accent, Mode, Theme, egui};

const LIVE: View = View::Live { caret: None };
const SAMPLE: &str = "## Café\n\nSome **bold** text and a [link](notes://ferry).\n\n9. Parent\n   - [ ] Bell\n     detail\n10. Next\n\n";

fn context() -> egui::Context {
    let ctx = egui::Context::default();
    dutchy_egui::install(&ctx, Theme::default());
    ctx
}

fn frame(ctx: &egui::Context, mut check: impl FnMut(&mut Ui)) {
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800., 720.),
            )),
            ..Default::default()
        },
        |ui| check(ui),
    )
    .textures_delta
    .clear();
}

fn check_full(ui: &Ui, p: &Projection) {
    let full = Rendered::new(&p.source, p.view, p.palette, ui, p.width);
    assert!(p.tasks.iter().map(|t| t.offset).eq(full.tasks));
    for (span, link) in full.links {
        assert_eq!(p.links_at(span.start)[0].href, link.href);
    }
    let g = &p.galley;
    assert_eq!(g.text(), full.galley.text());
    assert_eq!(g.end().index.0, p.source.chars().count());
    assert_eq!(g.rows.len(), full.galley.rows.len());
    for (row, expected) in g.rows.iter().zip(&full.galley.rows) {
        assert_eq!(row.rect(), expected.rect());
        assert_eq!(row.ends_with_newline, expected.ends_with_newline);
    }
    let mut end = 0;
    for section in &g.job.sections {
        assert_eq!(section.byte_range.start.0, end);
        end = section.byte_range.end.0;
        assert!(g.text().is_char_boundary(end));
    }
    assert_eq!(end, g.text().len());
}

#[test]
fn unicode_edit_and_caret_moves_reuse_unaffected_rows_and_rebase_metadata() {
    frame(&context(), |ui| {
        let mut slot = None;
        let mut text = SAMPLE.repeat(85);
        let palette = Theme::default().palette;
        let p = Projection::of(&mut slot, &text, LIVE, palette, ui, 215.);
        assert!(p.parts.len() >= 4);
        let first = p.parts[0].rendered.clone();
        let last = p.parts.last().unwrap().rendered.clone();
        let row = p.galley.rows.last().unwrap().row.clone();
        let at = text.find("Some").unwrap() + 4;
        text.insert_str(at, " été");
        let p = Projection::of(&mut slot, &text, LIVE, palette, ui, 215.);
        assert!(!Arc::ptr_eq(&first, &p.parts[0].rendered));
        assert!(Arc::ptr_eq(&last, &p.parts.last().unwrap().rendered));
        assert!(Arc::ptr_eq(&row, &p.galley.rows.last().unwrap().row));
        let index = text[..text.rfind("detail").unwrap()].chars().count();
        assert_eq!(p.list_line(&text, index), Some(true));
        check_full(ui, p);
        let middle = p.parts[1].rendered.clone();
        for caret in [text.find("bold"), text.rfind("bold"), None] {
            let p = Projection::of(&mut slot, &text, View::Live { caret }, palette, ui, 215.);
            assert!(Arc::ptr_eq(&middle, &p.parts[1].rendered));
            check_full(ui, p);
        }
    });
}

#[test]
fn structure_changes_and_reference_definitions_match_whole_document() {
    frame(&context(), |ui| {
        let mut slot = None;
        let text = format!(
            "{}> - Quote\n>   detail\n\nHeading\n===\n\n|a|b|\n|-|-|\n|1|2|\n\n{}",
            SAMPLE.repeat(23),
            SAMPLE.repeat(24)
        );
        let loose = format!(
            "- first\n\n{}- last\n\n{text}",
            "  another paragraph\n\n".repeat(120)
        );
        for view in [LIVE, View::Source] {
            for source in [
                text.clone(),
                format!("~~~\n{text}"),
                format!("~~~\n{text}~~~\n\n{text}"),
                loose.clone(),
                format!("[go][ref]\n\n{text}[ref]: notes://target"),
                text.replace('\n', "\r\n"),
                text.clone(),
            ] {
                let p =
                    Projection::of(&mut slot, &source, view, Theme::default().palette, ui, 320.);
                check_full(ui, p);
            }
        }
    });
}

#[test]
fn idle_reuse_stops_on_reflow_theme_scale_or_font_replacement() {
    let ctx = context();
    let mut slot = None;
    let text = SAMPLE.repeat(24);
    let mut render = |mode, width| {
        frame(&ctx, |ui| {
            Projection::of(
                &mut slot,
                &text,
                LIVE,
                Theme::new(Accent::Orange, mode).palette,
                ui,
                width,
            );
        });
        slot.as_ref().unwrap().galley.clone()
    };
    let a = render(Mode::Light, 320.);
    assert!(Arc::ptr_eq(&a, &render(Mode::Light, 320.)));
    let b = render(Mode::Light, 140.);
    assert!(b.rows.len() > a.rows.len());
    let c = render(Mode::Dark, 140.);
    assert_ne!(b.job.sections, c.job.sections);
    ctx.set_pixels_per_point(1.5);
    let d = render(Mode::Dark, 140.);
    assert_eq!(d.pixels_per_point, 1.5);
    let mut defs = ctx.fonts(|f| f.definitions().clone());
    defs.font_data.insert(
        "additional".into(),
        defs.font_data.values().next().unwrap().clone(),
    );
    ctx.set_fonts(defs);
    assert!(!Arc::ptr_eq(&d, &render(Mode::Dark, 140.)));
}

#[test]
fn moving_through_prose_keeps_layout_until_markers_are_revealed() {
    frame(&context(), |ui| {
        let mut slot = None;
        let text = SAMPLE.repeat(50);
        let mut render = |caret| {
            Projection::of(
                &mut slot,
                &text,
                View::Live { caret },
                Theme::default().palette,
                ui,
                300.,
            )
            .galley
            .clone()
        };
        let hidden = render(None);
        assert!(Arc::ptr_eq(&hidden, &render(text.find("Some"))));
        let revealed = render(text.find("bold"));
        assert_ne!(hidden.text(), revealed.text());
        assert!(Arc::ptr_eq(&revealed, &render(text.find("old"))));
    });
}

#[test]
fn opening_and_resizing_only_shape_a_small_subset_of_a_long_note() {
    frame(&context(), |ui| {
        let text = SAMPLE.repeat(1800);
        let mut slot = None;
        for width in [720., 320., 530.] {
            let p = Projection::of(&mut slot, &text, LIVE, Theme::default().palette, ui, width);
            let shaped = p
                .parts
                .iter()
                .filter(|p| p.rendered.galley.num_vertices > 0)
                .count();
            assert!(
                shaped > 0 && shaped < 8,
                "shaped {shaped} of {} groups",
                p.parts.len()
            );
            assert_eq!(p.galley.end().index.0, text.chars().count());
            assert!(p.galley.rect.width() <= width + 1.);
        }
    });
}

#[test]
fn distant_caret_materializes_only_its_group_in_live_and_source_views() {
    frame(&context(), |ui| {
        let text = SAMPLE.repeat(500);
        let at = SAMPLE.len() * 250 + SAMPLE.find("bold").unwrap();
        for view in [LIVE, View::Source] {
            let mut slot = None;
            let p = Projection::of(&mut slot, &text, view, Theme::default().palette, ui, 350.);
            let i = p.parts.partition_point(|p| p.range.end < at);
            assert!(p.parts[i].rendered.estimated);
            let top = p.parts[0].rendered.clone();
            let next = if view == LIVE {
                View::Live { caret: Some(at) }
            } else {
                view
            };
            let p = Projection::in_window(
                &mut slot,
                &text,
                next,
                Theme::default().palette,
                ui,
                350.,
                Window::new(ui).at(Some(at)),
            );
            assert!(!p.parts[i].rendered.estimated);
            assert!(p.parts[i + 1].rendered.estimated);
            assert!(Arc::ptr_eq(&top, &p.parts[0].rendered));
            assert!(p.parts[i].rendered.galley.text().contains("**bold**"));
            assert_eq!(p.galley.end().index.0, text.chars().count());
            if view == LIVE {
                let link = at + text[at..].find("link").unwrap();
                assert_eq!(p.links_at(link)[0].href, "notes://ferry");
            }
        }
    });
}

#[test]
fn estimates_yield_to_real_content_and_leave_no_trailing_space() {
    frame(&context(), |ui| {
        let text = format!("{}End of note", "## Café\n\nA **long** [link](https://example.org/a-long-path-that-does-not-wrap) on the canal.\n\n".repeat(420));
        let mut slot = None;
        let p = Projection::of(&mut slot, &text, LIVE, Theme::default().palette, ui, 330.);
        assert!(p.parts.iter().any(|part| part.rendered.estimated));
        let p = Projection::in_window(
            &mut slot,
            &text,
            LIVE,
            Theme::default().palette,
            ui,
            330.,
            Window::all(),
        );
        assert!(
            p.parts.iter().all(|part| !part.rendered.estimated
                && part.height == part.rendered.galley.rect.height())
        );
        let last = p.galley.rows.last().unwrap();
        assert_eq!(last.text(), "End of note");
        assert!((last.rect().bottom() - p.galley.rect.bottom()).abs() < 1.);
        let height = p.galley.rect.height();
        let appended = format!("{text}\n\nAnother paragraph.");
        let changed = Projection::of(
            &mut slot,
            &appended,
            LIVE,
            Theme::default().palette,
            ui,
            330.,
        );
        assert!(changed.galley.rect.height() > height);
    });
}

#[test]
fn first_visit_shapes_only_a_small_neighborhood_and_reuses_it() {
    frame(&context(), |ui| {
        let text = SAMPLE.repeat(1800);
        let palette = Theme::default().palette;
        for view in [LIVE, View::Source] {
            let mut slot = None;
            let p = Projection::of(&mut slot, &text, view, palette, ui, 600.);
            let measured = |p: &Projection| {
                p.parts
                    .iter()
                    .filter(|part| !part.rendered.estimated)
                    .map(|part| part.range.len())
                    .sum::<usize>()
            };
            let initial = measured(p);
            let y = p.galley.rect.height() * 0.5;
            let bounds = ui.max_rect().translate(egui::vec2(0., -y));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(bounds));
            child.set_clip_rect(ui.clip_rect());
            let p = Projection::of(&mut slot, &text, view, palette, &child, 600.);
            let added = measured(p) - initial;
            assert!((1..=2048).contains(&added), "shaped {added} new bytes");
            assert!(
                p.parts
                    .iter()
                    .filter(|part| part.top <= y + 720. && part.top + part.height >= y)
                    .all(|part| !part.rendered.estimated)
            );
            let held = p.galley.clone();
            let p = Projection::of(&mut slot, &text, view, palette, &child, 600.);
            assert!(Arc::ptr_eq(&held, &p.galley));
        }
    });
}

#[test]
fn smaller_groups_keep_complete_nested_blocks_and_task_offsets() {
    frame(&context(), |ui| {
        let list = format!(
            "1. Crossing\n{}2. Finish\n\n",
            "   - [ ] Bell\n     Check the sound\n".repeat(24)
        );
        let text = format!("{SAMPLE}{list}~~~\n{SAMPLE}~~~\n\n").repeat(36);
        let mut slot = None;
        let palette = Theme::default().palette;
        let p = Projection::of(&mut slot, &text, LIVE, palette, ui, 390.);
        let at = text.rfind("Bell\n     Check").unwrap();
        let part = p.parts.iter().find(|p| p.range.contains(&at)).unwrap();
        assert!(text[part.range.clone()].contains(list.trim_end()));
        let full = Projection::in_window(&mut slot, &text, LIVE, palette, ui, 390., Window::all());
        check_full(ui, full);
    });
}

mod single;

mod mixed;
