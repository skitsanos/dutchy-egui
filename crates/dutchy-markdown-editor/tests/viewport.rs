//! Exercise the actual shapes delivered to egui, including scrolled frames.
use dutchy_egui::{
    Accent, Mode, Theme,
    egui::{self, Event, Key, Modifiers, Shape},
};
use dutchy_markdown_editor::MarkdownEditor;

fn note() -> String {
    (0..400)
        .map(|i| format!("## Stop {i}\n\n- [ ] Café {i}\n  continuation for the **crossing**\n\n"))
        .collect()
}

#[test]
fn scrolling_limits_text_and_task_paint_without_changing_content_height() {
    for (mode, scale) in [(Mode::Light, 1.), (Mode::Dark, 1.5)] {
        let ctx = egui::Context::default();
        dutchy_egui::install(&ctx, Theme::new(Accent::Orange, mode));
        ctx.set_pixels_per_point(scale);
        let mut editor = MarkdownEditor::new("viewport");
        let mut text = note();
        let mut height = 0.;
        let mut previous = String::new();
        for fraction in [0., 0.5, 1., 0.] {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(480., 360.),
                )),
                ..Default::default()
            };
            let mut size = 0.;
            let mut out = ctx.run_ui(input, |ui| {
                size = egui::ScrollArea::vertical()
                    .vertical_scroll_offset(fraction * (height - 360.))
                    .show(ui, |ui| {
                        editor.show(ui, &mut text);
                    })
                    .content_size
                    .y;
            });
            out.textures_delta.clear();
            assert!(size > 20000.);
            if height > 0. {
                assert_eq!(height, size);
            }
            height = size;
            let field = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.text().contains("Stop 399") => Some(t),
                    _ => None,
                })
                .unwrap();
            let rows = &field.galley.rows;
            assert!(
                (4..24).contains(&rows.len()),
                "{} rows submitted at {fraction}",
                rows.len()
            );
            assert!(out.shapes.len() < 80, "offscreen tasks generated paint");
            let visible: String = rows
                .iter()
                .flat_map(|r| r.glyphs.iter().map(|g| g.chr))
                .collect();
            assert_ne!(visible, previous);
            if fraction == 0. {
                assert!(visible.contains("Stop 0"));
            }
            if fraction == 1. {
                assert!(visible.contains("Stop 399"));
            }
            previous = visible;
        }
    }
}

#[test]
fn whole_document_selection_and_undo_cross_the_viewport() {
    let ctx = egui::Context::default();
    dutchy_egui::install(&ctx, Theme::default());
    let mut editor = MarkdownEditor::new("selection");
    let mut text = note().repeat(3);
    assert!(text.len() >= 64 * 1024);
    let mut frame = |events: Vec<Event>| {
        let input = egui::RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(450., 300.),
            )),
            ..Default::default()
        };
        ctx.run_ui(input, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                editor.show(ui, &mut text);
            });
        })
        .textures_delta
        .clear();
        text.clone()
    };
    let command = |key| {
        [true, false]
            .map(|pressed| Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::COMMAND,
            })
            .to_vec()
    };
    frame(vec![]);
    ctx.memory_mut(|m| m.request_focus(egui::Id::unique("selection").with("document")));
    frame(vec![]);
    frame(command(Key::A));
    assert_eq!(
        frame(vec![Event::Text("Replacement".into())]),
        "Replacement"
    );
    assert_eq!(frame(command(Key::Z)), note().repeat(3));
}

#[test]
fn clicking_a_scrolled_task_changes_its_own_source_marker() {
    let ctx = egui::Context::default();
    dutchy_egui::install(&ctx, Theme::default());
    let mut editor = MarkdownEditor::new("tasks");
    let prefix = "Earlier **notes** with café stops.\n\n".repeat(900);
    let mut text = prefix.clone() + &note();
    let mut frame = |events: Vec<Event>, offset: f32| {
        let input = egui::RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(480., 360.),
            )),
            ..Default::default()
        };
        let mut height = 0.;
        let mut out = ctx.run_ui(input, |ui| {
            height = egui::ScrollArea::vertical()
                .vertical_scroll_offset(offset)
                .show(ui, |ui| {
                    editor.show(ui, &mut text);
                })
                .content_size
                .y;
        });
        out.textures_delta.clear();
        (height, out.shapes)
    };
    let offset = frame(vec![], 0.).0 - 360.;
    let shapes = frame(vec![], offset).1;
    let pos = shapes
        .into_iter()
        .filter_map(|s| match s.shape {
            Shape::Rect(r)
                if r.rect.size() == egui::Vec2::splat(dutchy_egui::tokens::control::INDICATOR) =>
            {
                Some(r.rect.center())
            }
            _ => None,
        })
        .next_back()
        .unwrap();
    for pressed in [true, false] {
        frame(
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
            offset,
        );
    }
    assert_eq!(
        text,
        prefix + &note().replace("[ ] Café 399", "[x] Café 399")
    );
}

#[test]
fn resizing_a_scrolled_document_keeps_the_same_paragraph_in_view() {
    let ctx = egui::Context::default();
    dutchy_egui::install(&ctx, Theme::default());
    let mut editor = MarkdownEditor::new("reflow");
    let mut text=(0..650).map(|i|format!("## Stop {i}\n\nA **morning** ride with a long wrapping paragraph at the café beside the canal.\n\n- [ ] Bell {i}\n\n")).collect();
    let mut frame = |width: f32, offset: Option<f32>| {
        let mut height = 0.;
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, 550.),
                )),
                ..Default::default()
            },
            |ui| {
                let mut area = egui::ScrollArea::vertical().animated(false);
                if let Some(y) = offset {
                    area = area.vertical_scroll_offset(y);
                }
                height = area
                    .show(ui, |ui| {
                        editor.show(ui, &mut text);
                    })
                    .content_size
                    .y;
            },
        );
        out.textures_delta.clear();
        let field = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text().contains("Stop 0") => Some(t),
                _ => None,
            })
            .unwrap();

        let titles: Vec<_> = field
            .galley
            .rows
            .iter()
            .map(|r| r.text())
            .filter(|s| s.contains("Stop "))
            .collect();
        assert!(!titles.is_empty());
        for r in &field.galley.rows {
            if !r.text().trim().is_empty() && (0.0..550.).contains(&(field.pos.y + r.pos.y)) {
                assert!(
                    !r.visuals.mesh.vertices.is_empty(),
                    "unmeasured visible row"
                );
            }
        }
        (height, titles, field.galley.text().contains("Stop 649"))
    };
    let (height, _, complete) = frame(800., None);
    assert!(!complete, "the opening frame indexed the entire document");
    assert!(height > 20000.);
    let (_, first, complete) = frame(800., Some(height * 0.5));
    assert!(complete, "a distant scroll must make the tail available");
    frame(290., None);
    let (_, next, _) = frame(290., None);
    assert!(
        first.iter().any(|t| next.contains(t)),
        "{first:?} -> {next:?}"
    );
}

#[test]
fn first_click_on_a_task_preserves_the_unread_tail() {
    for (mode, scale) in [(Mode::Light, 1.), (Mode::Dark, 1.5)] {
        let ctx = egui::Context::default();
        dutchy_egui::install(&ctx, Theme::new(Accent::Orange, mode));
        ctx.set_pixels_per_point(scale);
        let mut editor = MarkdownEditor::new("first-task");
        let original = note().repeat(4);
        let mut text = original.clone();
        let mut frame = |events| {
            let input = egui::RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(480., 500.),
                )),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    editor.show(ui, &mut text);
                });
            });
            out.textures_delta.clear();
            out.shapes
                .into_iter()
                .find_map(|s| match s.shape {
                    Shape::Rect(r)
                        if r.rect.size()
                            == egui::Vec2::splat(dutchy_egui::tokens::control::INDICATOR) =>
                    {
                        Some(r.rect.center())
                    }
                    _ => None,
                })
                .unwrap()
        };
        let pos = frame(vec![]);
        for pressed in [true, false] {
            assert_eq!(
                frame(vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE
                    }
                ]),
                pos
            );
        }
        assert_eq!(text, original.replacen("[ ] Café 0", "[x] Café 0", 1));
    }
}

#[test]
fn replacing_a_selection_across_single_block_slices_keeps_the_tail() {
    use egui::text::{CCursor, CCursorRange};
    for (mode, scale) in [(Mode::Light, 1.), (Mode::Dark, 1.5)] {
        let original = match mode {
            Mode::Light => "Café on the bridge. ".repeat(4200),
            _ => format!("~~~rust\n{}~~~", "let café = 42; // bell\n".repeat(3600)),
        };
        let ctx = egui::Context::default();
        dutchy_egui::install(&ctx, Theme::new(Accent::Orange, mode));
        ctx.set_pixels_per_point(scale);
        let mut editor = MarkdownEditor::new("one");
        let mut text = original.clone();
        let id = egui::Id::unique("one").with("document");
        let mut frame = |events| {
            let input = egui::RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(480., 420.),
                )),
                ..Default::default()
            };
            ctx.run_ui(input, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    editor.show(ui, &mut text);
                });
            })
            .textures_delta
            .clear();
            text.clone()
        };
        frame(vec![]);
        ctx.memory_mut(|m| m.request_focus(id));
        frame(vec![]);
        let mut state = egui::TextEdit::load_state(&ctx, id).unwrap();
        state.cursor.set_char_range(Some(CCursorRange::two(
            CCursor::new(1300),
            CCursor::new(4800),
        )));
        state.store(&ctx, id);
        let mut expected = original.chars().take(1300).collect::<String>();
        expected.push('渡');
        expected.extend(original.chars().skip(4800));
        assert_eq!(frame(vec![Event::Text("渡".into())]), expected);
    }
}
