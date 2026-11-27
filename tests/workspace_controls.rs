//! Keyboard, pointer and layout checks for the workspace controls.

mod common;

use dutchy_egui::{
    Accent, Icon, Modal, ModalWidth, Mode, OptionTile, OptionTileGroup, Sidebar, SidebarItem,
    Textarea, Theme,
};
use egui::{
    Event, Id, Key, Modifiers, PointerButton, Pos2, Rect,
    accesskit::{Action, ActionData, ActionRequest, AriaCurrent, Role},
    vec2,
};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

#[test]
fn option_tiles_wrap_and_offer_one_tab_stop_with_exclusive_selection() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = Harness::builder()
            .with_size(vec2(262.0, 460.0))
            .with_pixels_per_point(scale)
            .with_context_setup(move |ctx| common::install(ctx, Theme::new(Accent::Orange, mode)))
            .build_ui_state(
                |ui, state: &mut (Option<u8>, u8)| {
                    let _ = ui.button("Before");
                    if ui
                        .add(
                            OptionTileGroup::new(
                                "formats",
                                &mut state.0,
                                &[
                                    OptionTile::new(1, "Square").aspect_ratio(1, 1),
                                    OptionTile::new(2, "Unavailable").enabled(false),
                                    OptionTile::new(3, "Wide").aspect_ratio(16, 9),
                                ],
                            )
                            .accessible_name("Canvas format"),
                        )
                        .changed()
                    {
                        state.1 += 1;
                    }
                    let _ = ui.button("After");
                },
                (Some(1), 0),
            );
        let square = h.get_by_role_and_label(Role::RadioButton, "Square");
        let wide = h.get_by_role_and_label(Role::RadioButton, "Wide");
        assert!(wide.rect().top() > square.rect().top());
        h.get_by_role_and_label(Role::RadioGroup, "Canvas format");
        h.get_by_label("Before").focus();
        h.run_steps(2);
        h.key_press(Key::Tab);
        h.run_steps(2);
        assert!(h.get_by_label("Square").is_focused());
        h.key_press(Key::ArrowRight);
        h.run_steps(2);
        assert_eq!(h.state().0, Some(3));
        assert!(h.get_by_label("Wide").is_focused());
        h.key_press(Key::Tab);
        h.run_steps(2);
        assert!(h.get_by_label("After").is_focused());
        h.get_by_label("Unavailable").click();
        h.run_steps(2);
        assert_eq!(h.state().0, Some(3));
        h.get_by_label("Square").click();
        h.run_steps(2);
        assert_eq!(h.state().0, Some(1));
        assert_eq!(h.state().1, 2);
        assert!(h.get_by_label("Square").is_focused());
        h.check_accessibility();
    }
}

#[test]
fn sidebar_roves_without_routing_until_activated_and_preserves_compact_semantics() {
    for (compact, scale) in [(false, 1.0), (true, 2.0)] {
        let mut h = Harness::builder()
            .with_pixels_per_point(scale)
            .with_context_setup(move |ctx| {
                let mode = if compact { Mode::Dark } else { Mode::Light };
                common::install(ctx, Theme::new(Accent::Orange, mode));
            })
            .build_ui_state(
                |ui, state: &mut Vec<u8>| {
                    let items = [
                        SidebarItem::new(1, "Drafts", Icon::List).count(103),
                        SidebarItem::new(2, "Unavailable", Icon::Check).enabled(false),
                        SidebarItem::new(3, "Exports", Icon::Download).separator_before(true),
                    ];
                    let _ = ui.button("Before");
                    let result = Sidebar::new("sections", &items)
                        .accessible_name("Destinations")
                        .active(&1)
                        .compact(compact)
                        .show(ui);
                    state.extend(result.requested);
                    let _ = ui.button("After");
                },
                Vec::new(),
            );
        h.get_by_role_and_label(Role::Navigation, "Destinations");
        let drafts = h.get_by_role_and_label(Role::Button, "Drafts");
        assert_eq!(
            drafts.accesskit_node().description().as_deref(),
            Some("103")
        );
        assert_eq!(
            drafts.accesskit_node().aria_current(),
            Some(AriaCurrent::Page)
        );
        h.get_by_label("Before").focus();
        h.run_steps(2);
        h.key_press(Key::Tab);
        h.run_steps(2);
        assert!(h.get_by_label("Drafts").is_focused());
        h.key_press(Key::ArrowDown);
        h.run_steps(2);
        assert!(h.get_by_label("Exports").is_focused());
        assert!(h.state().is_empty());
        h.key_press(Key::Enter);
        h.run_steps(2);
        assert_eq!(h.state(), &[3]);
        assert_eq!(
            h.get_by_label("Drafts").accesskit_node().aria_current(),
            Some(AriaCurrent::Page)
        );
        h.key_press(Key::Tab);
        h.run_steps(2);
        assert!(h.get_by_label("After").is_focused());
        h.check_accessibility();
    }
}

struct Draft {
    text: String,
    height: f32,
    enabled: bool,
    viewport: Rect,
}

#[test]
fn textarea_resizes_with_pointer_keyboard_and_accesskit_without_editing_the_draft() {
    let text = "Keep this draft\n".repeat(30);
    let mut h = Harness::builder()
        .with_size(vec2(480.0, 500.0))
        .with_context_setup(|ctx| common::install(ctx, Theme::default()))
        .build_ui_state(
            |ui, draft: &mut Draft| {
                draft.viewport = ui
                    .add(
                        Textarea::new("draft", &mut draft.text)
                            .accessible_name("Draft")
                            .resizable(&mut draft.height, 96.0..=240.0)
                            .enabled(draft.enabled)
                            .show_count(true),
                    )
                    .interact_rect;
                let _ = ui.button("Continue");
            },
            Draft {
                text: text.clone(),
                height: 120.0,
                enabled: true,
                viewport: Rect::NOTHING,
            },
        );
    let name = "Resize Draft";
    assert_eq!(h.state().viewport.height(), 120.0);
    h.get_by_label("Draft").focus();
    h.run_steps(2);
    h.key_press(Key::Tab);
    h.run_steps(2);
    assert!(h.get_by_role_and_label(Role::Splitter, name).is_focused());
    h.key_press(Key::ArrowDown);
    h.run_steps(2);
    assert_eq!(h.state().height, 128.0);

    let start = h
        .get_by_role_and_label(Role::Splitter, name)
        .rect()
        .center();
    h.hover_at(start);
    h.run_steps(2);
    pointer(&mut h, start, true);
    h.event(Event::PointerMoved(start + vec2(0.0, 48.0)));
    h.run_steps(2);
    assert_eq!(h.state().height, 176.0);
    pointer(&mut h, start + vec2(0.0, 60.0), false);
    assert_eq!(h.state().height, 188.0);
    assert_eq!(h.state().viewport.height(), 188.0);

    let (target_node, target_tree) = h
        .get_by_role_and_label(Role::Splitter, name)
        .accesskit_node()
        .locate();
    let set = |height| {
        Event::AccessKitActionRequest(ActionRequest {
            action: Action::SetValue,
            target_node,
            target_tree,
            data: Some(ActionData::NumericValue(height)),
        })
    };
    h.event(set(1_000.0));
    h.run_steps(2);
    assert_eq!(h.state().height, 240.0);
    h.state_mut().enabled = false;
    h.run_steps(2);
    h.event(set(96.0));
    h.run_steps(2);
    assert_eq!(h.state().height, 240.0);
    assert_eq!(h.state().text, text);
    h.check_accessibility();
}

fn pointer<T>(h: &mut Harness<'_, T>, pos: Pos2, pressed: bool) {
    h.event(Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        modifiers: Modifiers::NONE,
        pressed,
    });
    h.run_steps(2);
}

#[test]
fn resize_grip_owns_a_drag_inside_the_split_modal_scroll_area() {
    let mut h = Harness::builder()
        .with_size(vec2(840.0, 520.0))
        .with_context_setup(|ctx| common::install(ctx, Theme::default()))
        .build_ui_state(
            |ui, state: &mut (bool, f32, String)| {
                Modal::new("notes", &mut state.0, "Editor")
                    .width(ModalWidth::Large)
                    .show_split(
                        ui.ctx(),
                        |ui| ui.label("Preview"),
                        |ui| {
                            ui.add(
                                Textarea::new("note", &mut state.2)
                                    .accessible_name("Note")
                                    .resizable(&mut state.1, 96.0..=280.0),
                            );
                            ui.allocate_space(vec2(1.0, 500.0));
                        },
                    );
            },
            (true, 120.0, String::from("Original")),
        );
    h.run_steps(5);
    let grip = h.get_by_role_and_label(Role::Splitter, "Resize Note");
    let start = grip.rect().center();
    h.hover_at(start);
    h.run_steps(2);
    pointer(&mut h, start, true);
    h.event(Event::PointerMoved(start + vec2(0.0, 50.0)));
    h.run_steps(2);
    pointer(&mut h, start + vec2(0.0, 65.0), false);
    assert_eq!(h.state().1, 185.0);
    assert_eq!(h.state().2, "Original");
}

#[derive(Default)]
struct Dialog {
    open: bool,
    panes: Option<((Rect, Id), (Rect, Id))>,
}

#[test]
fn split_modal_reflows_in_source_order_without_changing_child_ids() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = Harness::builder()
            .with_size(vec2(940.0, 720.0))
            .with_pixels_per_point(scale)
            .with_context_setup(move |ctx| common::install(ctx, Theme::new(Accent::Orange, mode)))
            .build_ui_state(
                |ui, state: &mut Dialog| {
                    if ui.button("Open export options").clicked() {
                        state.open = true;
                    }
                    state.panes = Modal::new("export", &mut state.open, "Export options")
                        .width(ModalWidth::Large)
                        .show_split(
                            ui.ctx(),
                            |ui| {
                                let preview = ui.button("Preview option");
                                (preview.rect, preview.id)
                            },
                            |ui| {
                                let form = ui.button("Form option");
                                (form.rect, form.id)
                            },
                        )
                        .map(|response| response.inner);
                },
                Dialog::default(),
            );
        h.get_by_label("Open export options").focus();
        h.run();
        h.key_press(Key::Enter);
        h.run_steps(5);
        let (preview, form) = h.state().panes.unwrap();
        assert!(preview.0.right() < form.0.left());
        assert_eq!(preview.0.top(), form.0.top());

        h.set_size(vec2(385.0, 720.0));
        h.run_steps(4);
        let (stacked_preview, stacked_form) = h.state().panes.unwrap();
        assert!(stacked_preview.0.bottom() < stacked_form.0.top());
        assert_eq!(stacked_preview.0.left(), stacked_form.0.left());
        assert_eq!((preview.1, form.1), (stacked_preview.1, stacked_form.1));
        h.key_press(Key::Escape);
        h.run_steps(3);
        assert!(!h.state().open);
        assert!(h.get_by_label("Open export options").is_focused());
        h.check_accessibility();
    }
}

/// Every painted rectangle with the clip it was painted under.
fn painted_rects<T>(h: &Harness<'_, T>) -> Vec<(Rect, egui::epaint::RectShape)> {
    fn collect(clip: Rect, shape: &egui::Shape, out: &mut Vec<(Rect, egui::epaint::RectShape)>) {
        match shape {
            egui::Shape::Rect(rect) => out.push((clip, rect.clone())),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(clip, shape, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &h.output().shapes {
        collect(clipped.clip_rect, &clipped.shape, &mut out);
    }
    out
}

#[test]
fn resizable_textarea_frames_its_viewport_while_the_text_overflows() {
    let mut h = Harness::builder()
        .with_size(vec2(480.0, 400.0))
        .with_theme(egui::Theme::Light)
        .with_context_setup(|ctx| common::install(ctx, Theme::default()))
        .build_ui_state(
            |ui, draft: &mut Draft| {
                let _ = ui.button("Before");
                draft.viewport = ui
                    .add(
                        Textarea::new("draft", &mut draft.text)
                            .accessible_name("Draft")
                            .resizable(&mut draft.height, 96.0..=240.0),
                    )
                    .rect;
            },
            Draft {
                text: "Keep this draft\n".repeat(30),
                height: 120.0,
                enabled: true,
                viewport: Rect::NOTHING,
            },
        );
    h.run_steps(2);
    let p = Theme::default().palette;
    let viewport = h.state().viewport;
    assert_eq!(viewport.height(), 120.0);
    let whole = |color: egui::Color32, width: f32, target: Rect| {
        painted_rects(&h).into_iter().any(|(clip, shape)| {
            shape.stroke.color == color
                && (shape.stroke.width - width).abs() < 0.1
                && (shape.rect.min - target.min).length() < 0.5
                && (shape.rect.max - target.max).length() < 0.5
                && clip.contains_rect(shape.rect)
        })
    };
    assert!(
        whole(p.border, 2.0, viewport),
        "all four edges of the frame stay visible around the viewport"
    );

    h.get_by_label("Before").focus();
    h.run_steps(2);
    h.key_press(Key::Tab);
    h.run_steps(2);
    assert!(h.get_by_label("Draft").is_focused());
    let whole = |color: egui::Color32, width: f32, target: Rect| {
        painted_rects(&h).into_iter().any(|(clip, shape)| {
            shape.stroke.color == color
                && (shape.stroke.width - width).abs() < 0.1
                && (shape.rect.min - target.min).length() < 0.5
                && (shape.rect.max - target.max).length() < 0.5
                && clip.contains_rect(shape.rect)
        })
    };
    assert!(
        whole(p.primary, 2.0, viewport.expand(4.0)),
        "the focus ring surrounds the viewport without being clipped"
    );
}

#[test]
fn disabled_option_tiles_still_show_the_selection() {
    for group_enabled in [false, true] {
        let mut h = Harness::builder()
            .with_size(vec2(480.0, 200.0))
            .with_theme(egui::Theme::Light)
            .with_context_setup(|ctx| common::install(ctx, Theme::default()))
            .build_ui_state(
                move |ui, value: &mut Option<u8>| {
                    let tiles = [
                        OptionTile::new(1, "Square").enabled(group_enabled),
                        OptionTile::new(2, "Tall").enabled(false),
                        OptionTile::new(3, "Wide").enabled(false),
                    ];
                    ui.add(
                        OptionTileGroup::new("formats", value, &tiles)
                            .accessible_name("Canvas format")
                            .enabled(group_enabled),
                    );
                },
                Some(2),
            );
        h.run_steps(2);
        let fill = |label: &str| {
            let tile = h.get_by_role_and_label(Role::RadioButton, label).rect();
            painted_rects(&h)
                .into_iter()
                .find(|(_, shape)| {
                    shape.fill != egui::Color32::TRANSPARENT
                        && (shape.rect.min - tile.min).length() < 0.5
                        && (shape.rect.max - tile.max).length() < 0.5
                })
                .map(|(_, shape)| shape.fill)
                .unwrap_or_else(|| panic!("{label} paints a fill"))
        };
        let p = Theme::default().palette;
        assert_ne!(fill("Tall"), fill("Wide"), "group enabled: {group_enabled}");
        assert_ne!(
            fill("Tall"),
            p.foreground,
            "a disabled selection is dimmed, group enabled: {group_enabled}"
        );
    }
}
