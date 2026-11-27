//! Keyboard focus stays visible within scrollable workspace layouts.

mod common;

use dutchy_egui::{Accent, Modal, Mode, OptionTile, OptionTileGroup, Textarea, Theme};
use egui::{Key, Rect, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};

const APPEARANCES: [(Mode, f32); 2] = [(Mode::Light, 1.0), (Mode::Dark, 2.0)];

struct Tiles {
    selected: Option<usize>,
    viewport: Rect,
}

#[test]
fn home_and_end_reveal_the_newly_focused_option_tile() {
    for (mode, scale) in APPEARANCES {
        let mut h = Harness::builder()
            .with_size([220.0, 240.0])
            .with_pixels_per_point(scale)
            .with_context_setup(move |ctx| install(ctx, mode))
            .build_ui_state(
                |ui, state: &mut Tiles| {
                    let options: Vec<_> = (1..=10)
                        .map(|i| OptionTile::new(i, format!("Tile {i}")))
                        .collect();
                    state.viewport = egui::ScrollArea::vertical()
                        .max_height(140.0)
                        .show(ui, |ui| {
                            ui.set_max_width(105.0);
                            ui.add(OptionTileGroup::new("tiles", &mut state.selected, &options));
                        })
                        .inner_rect;
                },
                Tiles {
                    selected: Some(1),
                    viewport: Rect::NOTHING,
                },
            );
        let tile = |label| h.get_by_role_and_label(Role::RadioButton, label);
        assert!(!h.state().viewport.intersects(tile("Tile 10").rect()));
        tile("Tile 1").focus();
        h.run_steps(2);

        for (key, index, label) in [(Key::End, 10, "Tile 10"), (Key::Home, 1, "Tile 1")] {
            h.key_press(key);
            h.run_steps(4);
            let tile = h.get_by_role_and_label(Role::RadioButton, label);
            assert_eq!(h.state().selected, Some(index));
            assert!(tile.is_focused());
            assert!(
                h.state().viewport.contains_rect(tile.rect()),
                "{mode:?} {scale}×: focused tile {:?} outside {:?}",
                tile.rect(),
                h.state().viewport,
            );
        }
    }
}

struct Draft {
    open: bool,
    text: String,
    height: f32,
    editor: Rect,
    viewport: Rect,
}

#[test]
fn tab_reveals_the_textarea_viewport_in_a_scrolling_modal() {
    let original = "Draft line\n".repeat(60);
    for (mode, scale) in APPEARANCES {
        let mut h = Harness::builder()
            .with_size([460.0, 360.0])
            .with_pixels_per_point(scale)
            .with_context_setup(move |ctx| install(ctx, mode))
            .build_ui_state(
                |ui, draft: &mut Draft| {
                    Modal::new("edit", &mut draft.open, "Edit").show(ui.ctx(), |ui| {
                        draft.viewport = ui.clip_rect();
                        let _ = ui.button("Before");
                        ui.add_space(410.0);
                        draft.editor = ui
                            .add(
                                Textarea::new("draft", &mut draft.text)
                                    .accessible_name("Draft")
                                    .resizable(&mut draft.height, 96.0..=240.0),
                            )
                            .rect;
                    });
                },
                Draft {
                    open: true,
                    text: original.clone(),
                    height: 120.0,
                    editor: Rect::NOTHING,
                    viewport: Rect::NOTHING,
                },
            );
        h.get_by_label("Before").focus();
        h.run_steps(3);
        assert!(!h.state().viewport.intersects(h.state().editor));

        h.key_press(Key::Tab);
        h.run_steps(4);
        assert!(h.get_by_label("Draft").is_focused());
        let draft = h.state();
        assert!(
            draft.viewport.contains_rect(draft.editor),
            "{mode:?} {scale}×: focused editor {:?} outside {:?}",
            draft.editor,
            draft.viewport,
        );
        assert_eq!(draft.text, original);
        assert_eq!(draft.height, 120.0);
    }
}

fn install(ctx: &egui::Context, mode: Mode) {
    common::install(
        ctx,
        Theme::new(Accent::Orange, mode).with_reduced_motion(true),
    );
}
