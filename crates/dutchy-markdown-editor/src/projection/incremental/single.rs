use super::*;
#[test]
fn single_blocks_defer_offscreen_meshes_and_keep_source_coordinates() {
    frame(&context(), |ui| {
        let prose = "Café by the canal, a long ride home. ".repeat(1400);
        let fenced = format!(
            "~~~rust\n{}~~~",
            "let x = 1; // **literal**\n- [ ] not a task\n\n".repeat(1100)
        );
        for text in [&prose, &fenced] {
            let mut slot = None;
            let palette = Theme::default().palette;
            for width in [600., 330.] {
                let p = Projection::of(&mut slot, text, LIVE, palette, ui, width);
                let bytes: usize = p
                    .parts
                    .iter()
                    .filter(|p| !p.rendered.estimated)
                    .map(|p| p.range.len())
                    .sum();
                assert!(bytes < 12000, "shaped {bytes} bytes");
                assert_eq!(p.galley.text(), text);
                assert_eq!(p.galley.end().index.0, text.chars().count());
                assert!(p.tasks.is_empty());
                let y = p.galley.rect.height() * 0.5;
                let mut child = ui.new_child(
                    egui::UiBuilder::new().max_rect(ui.max_rect().translate(egui::vec2(0., -y))),
                );
                child.set_clip_rect(ui.clip_rect());
                let p = Projection::of(&mut slot, text, LIVE, palette, &child, width);
                assert_eq!(p.galley.text(), text);
                assert_eq!(
                    p.galley.rows.iter().filter(|r| r.ends_with_newline).count(),
                    text.matches('\n').count()
                );
                for row in p
                    .galley
                    .rows
                    .iter()
                    .filter(|r| (y..y + 720.).contains(&r.pos.y) && !r.text().is_empty())
                {
                    assert!(!row.visuals.mesh.vertices.is_empty());
                    assert!(row.size.x <= width + 1.);
                }
                let index = p.galley.cursor_from_pos(egui::vec2(60., y + 150.));
                let at = p.galley.pos_from_cursor(index);
                assert_eq!(
                    p.galley.cursor_from_pos(at.center().to_vec2()).index,
                    index.index
                );
            }
        }
    });
}

#[test]
fn long_inline_spans_and_fences_keep_their_context_across_cuts() {
    frame(&context(), |ui| {
        let phrase = "an **emphatic** ride to Café ".repeat(1200);
        let long_link = format!(
            "Read [{}](notes://ferry) now.",
            "where to cross ".repeat(2600)
        );
        let code = format!(
            "```md\n{}\n```\n",
            "## Hello **literal**\n- [ ] stay code\n\n".repeat(950)
        );
        for text in [&phrase, &long_link, &code] {
            let mut slot = None;
            let at = text.len() / 2;
            let view = View::Live { caret: Some(at) };
            let palette = Theme::default().palette;
            let p = Projection::of(&mut slot, text, view, palette, ui, 480.);
            assert!(p.parts.iter().any(|part| part.rendered.estimated));
            assert!(p.tasks.is_empty());
            if text == &long_link {
                assert_eq!(p.links_at(at)[0].href, "notes://ferry");
            }
            let p = Projection::in_window(&mut slot, text, view, palette, ui, 480., Window::all());
            let full = Rendered::new(text, view, palette, ui, 480.);
            assert_eq!(p.galley.text(), full.galley.text());
            if text == &code {
                check_full(ui, p);
            }
            for pair in p.parts.windows(2) {
                let end = pair[0].range.end;
                let next = pair[1].range.start;
                assert_eq!(&text[end..next], if text == &code { "\n" } else { "" });
                let row = pair[0].rendered.galley.rows.last().unwrap();
                if text != &code {
                    assert!(row.size.x > 360., "unexpected short row at {end}");
                }
            }
        }
    });
}
