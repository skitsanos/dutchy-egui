//! Anchored geometry, focus, and dismissal with ordinary egui content.

mod common;

use dutchy_egui::{
    Accent, Button, Checkbox, ControlSize, Modal, Mode, Popover, PopoverDismissal, Theme,
};
use egui::{
    Align, Key, Layout, Rect, Ui,
    accesskit::{HasPopup, Role},
};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

struct Host {
    open: bool,
    in_modal: bool,
    modal_open: bool,
    enabled: bool,
    edge: bool,
    checked: bool,
    outside: usize,
    trigger: Rect,
    following: Rect,
    dismissals: Vec<PopoverDismissal>,
}

impl Default for Host {
    fn default() -> Self {
        Self {
            open: false,
            in_modal: false,
            modal_open: false,
            enabled: true,
            edge: false,
            checked: false,
            outside: 0,
            trigger: Rect::NOTHING,
            following: Rect::NOTHING,
            dismissals: Vec::new(),
        }
    }
}

impl Host {
    fn show(&mut self, ui: &mut Ui) {
        if self.in_modal {
            let mut modal_open = self.modal_open;
            Modal::new("modal", &mut modal_open, "Workspace")
                .show(ui.ctx(), |ui| self.controls(ui));
            self.modal_open = modal_open;
        } else {
            if self.edge {
                ui.add_space((ui.available_height() - 80.0).max(0.0));
            }
            ui.with_layout(
                Layout::top_down(if self.edge { Align::Max } else { Align::Min }),
                |ui| self.controls(ui),
            );
        }
    }

    fn controls(&mut self, ui: &mut Ui) {
        let result = Popover::new("filters", &mut self.open, "Artwork filters")
            .enabled(self.enabled)
            .show(
                ui,
                |ui| ui.add(Button::new("Filters").size(ControlSize::Small)),
                |ui| {
                    ui.add(Checkbox::new("only-saved", &mut self.checked, "Saved only"));
                    if ui
                        .add(Button::new("Done").size(ControlSize::Small))
                        .clicked()
                    {
                        ui.close();
                    }
                },
            );
        self.trigger = result.trigger.rect;
        self.dismissals.extend(result.dismissed);
        let following = ui
            .with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add(Button::new("Other action").size(ControlSize::Small))
            })
            .inner;
        self.following = following.rect;
        self.outside += usize::from(following.clicked());
    }
}

fn harness(size: [f32; 2], mode: Mode, scale: f32) -> Harness<'static, Host> {
    Harness::builder()
        .with_size(size)
        .with_pixels_per_point(scale)
        .with_context_setup(move |ctx| {
            common::install(
                ctx,
                Theme::new(Accent::Orange, mode).with_reduced_motion(true),
            )
        })
        .build_ui_state(|ui, host: &mut Host| host.show(ui), Host::default())
}

fn press(h: &mut Harness<'_, Host>, key: Key) {
    h.key_press(key);
    h.run();
}

#[test]
fn keyboard_enters_content_and_escape_restores_trigger() {
    let mut h = harness([600.0, 360.0], Mode::Light, 1.0);
    h.run();
    h.get_by_role_and_label(Role::Button, "Filters").focus();
    h.run();
    press(&mut h, Key::Enter);
    assert!(h.state().open);
    let trigger = h.get_by_role_and_label(Role::Button, "Filters");
    assert_eq!(
        trigger.accesskit_node().data().has_popup(),
        Some(HasPopup::Dialog)
    );
    assert_eq!(trigger.accesskit_node().data().is_expanded(), Some(true));
    h.get_by_role_and_label(Role::Dialog, "Artwork filters");
    press(&mut h, Key::Tab);
    assert!(
        h.get_by_role_and_label(Role::CheckBox, "Saved only")
            .is_focused()
    );
    press(&mut h, Key::Space);
    assert!(h.state().checked && h.state().open);
    press(&mut h, Key::Escape);
    assert!(!h.state().open);
    assert_eq!(h.state().dismissals, [PopoverDismissal::Escape]);
    assert!(
        h.get_by_role_and_label(Role::Button, "Filters")
            .is_focused()
    );
    assert_eq!(h.state().outside, 0);
}

#[test]
fn pointer_content_and_outside_dismissal_preserve_the_host_action() {
    let mut h = harness([600.0, 360.0], Mode::Dark, 2.0);
    h.run();
    h.get_by_role_and_label(Role::Button, "Filters").click();
    h.run();
    h.get_by_role_and_label(Role::Button, "Done").click();
    h.run();
    assert_eq!(h.state().dismissals, [PopoverDismissal::Content]);
    assert!(
        h.get_by_role_and_label(Role::Button, "Filters")
            .is_focused()
    );
    h.get_by_role_and_label(Role::Button, "Filters")
        .click_accesskit();
    h.run();
    let outside = h.get_by_role_and_label(Role::Button, "Other action");
    let popup = h
        .get_by_role_and_label(Role::Dialog, "Artwork filters")
        .rect();
    assert!(!popup.intersects(outside.rect()));
    outside.click();
    h.run();
    assert_eq!(h.state().outside, 1);
    assert!(!h.state().open);
    assert_eq!(
        h.state().dismissals,
        [PopoverDismissal::Content, PopoverDismissal::Outside]
    );
}

#[test]
fn an_escape_inside_a_modal_dismisses_only_the_popup_first() {
    let mut h = harness([580.0, 490.0], Mode::Dark, 2.0);
    h.state_mut().in_modal = true;
    h.state_mut().modal_open = true;
    h.run();
    h.get_by_role_and_label(Role::Button, "Filters").click();
    h.run();
    h.get_by_role_and_label(Role::Dialog, "Artwork filters");
    press(&mut h, Key::Escape);
    assert!(h.state().modal_open);
    assert_eq!(h.state().dismissals, [PopoverDismissal::Escape]);
    assert!(
        h.get_by_role_and_label(Role::Button, "Filters")
            .is_focused()
    );
    press(&mut h, Key::Escape);
    assert!(!h.state().modal_open);
}

#[test]
fn held_activation_keys_do_not_toggle_the_popup_repeatedly() {
    for key in [Key::Enter, Key::Space] {
        let mut h = harness([600.0, 360.0], Mode::Light, 1.0);
        h.run();
        h.get_by_role_and_label(Role::Button, "Filters").focus();
        h.run();
        h.key_down(key);
        h.run();
        assert!(h.state().open);
        h.event(egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: true,
            modifiers: egui::Modifiers::NONE,
        });
        h.key_up(key);
        h.run();
        assert!(h.state().open);
        press(&mut h, key);
        assert!(!h.state().open);
        assert_eq!(h.state().dismissals, [PopoverDismissal::Trigger]);
    }
}

#[test]
fn edge_placement_fits_without_moving_nearby_controls_and_disabling_closes() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = harness([246.0, 280.0], mode, scale);
        h.state_mut().edge = true;
        h.run();
        let after = h.state().following;
        h.get_by_role_and_label(Role::Button, "Filters").click();
        h.run();
        let surface = h
            .get_by_role_and_label(Role::Dialog, "Artwork filters")
            .rect();
        assert!(h.ctx.content_rect().contains_rect(surface), "{surface:?}");
        assert!(surface.bottom() <= h.state().trigger.top(), "{surface:?}");
        assert_eq!(h.state().following, after);
        h.state_mut().enabled = false;
        h.run();
        assert!(!h.state().open);
        assert_eq!(h.state().dismissals, [PopoverDismissal::AnchorUnavailable]);
        assert!(
            h.query_by_role_and_label(Role::Dialog, "Artwork filters")
                .is_none()
        );
    }
}
