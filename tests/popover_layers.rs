//! Dismissal ownership across native egui floating layers.

mod common;

use dutchy_egui::{Accent, Button, Modal, Mode, Popover, PopoverDismissal, Theme};
use egui::{Area, Event, Id, Key, Modifiers, Order, Popup, Pos2, Ui, accesskit::Role, pos2};
use egui_kittest::{Harness, kittest::Queryable};

#[derive(Default)]
struct Panel {
    open: bool,
    child_open: bool,
    show_note: bool,
    tip: bool,
    dismissals: Vec<PopoverDismissal>,
}

impl Panel {
    fn show(&mut self, ui: &mut Ui) {
        let result = Popover::new("filters", &mut self.open, "Filters")
            .width(240.0)
            .show(
                ui,
                |ui| ui.add(Button::new("Open filters")),
                |ui| {
                    let anchor = ui.add(Button::new("Open choices"));
                    if anchor.clicked() {
                        self.child_open = true;
                    }
                    if self.tip {
                        // egui keeps a hover tooltip on screen through Escape.
                        anchor.clone().on_hover_text("Lists the choices");
                    }
                    Popup::from_response(&anchor)
                        .open_bool(&mut self.child_open)
                        .show(|ui| ui.label("Choice list"));
                    if self.show_note {
                        Area::new(Id::unique("filters-note"))
                            .order(Order::Foreground)
                            .fixed_pos(pos2(440.0, 90.0))
                            .show(ui.ctx(), |ui| ui.label("Filter note"));
                    }
                },
            );
        self.dismissals.extend(result.dismissed);
    }
}

#[derive(Default)]
struct Host {
    panel: Panel,
    modal_open: Option<bool>,
    outside_before: Option<bool>,
    /// Draw the outside panel as an egui popup at this position.
    outside_popup: bool,
    outside_at: Option<Pos2>,
    outside_clicks: usize,
}

impl Host {
    fn show(&mut self, ui: &mut Ui) {
        if self.outside_before == Some(true) {
            self.outside(ui);
        }
        if let Some(open) = &mut self.modal_open {
            Modal::new("setup", open, "Setup").show(ui.ctx(), |ui| self.panel.show(ui));
        } else {
            self.panel.show(ui);
        }
        if self.outside_before == Some(false) {
            self.outside(ui);
        }
    }

    fn outside(&mut self, ui: &Ui) {
        let at = self.outside_at.unwrap_or(pos2(440.0, 90.0));
        let content = |ui: &mut Ui| {
            let action = ui.add(Button::new("Outside action"));
            if action.clicked() {
                action.request_focus();
                self.outside_clicks += 1;
            }
        };
        if self.outside_popup {
            Popup::new(
                Id::unique("outside-popup"),
                ui.ctx().clone(),
                at,
                ui.layer_id(),
            )
            .open(true)
            .show(content);
        } else {
            Area::new(Id::unique("outside-panel"))
                .order(Order::Foreground)
                .fixed_pos(at)
                .show(ui.ctx(), content);
        }
    }
}

fn harness(host: Host, mode: Mode, scale: f32) -> Harness<'static, Host> {
    Harness::builder()
        .with_size([640.0, 620.0])
        .with_pixels_per_point(scale)
        .with_context_setup(move |ctx| {
            common::install(
                ctx,
                Theme::new(Accent::Orange, mode).with_reduced_motion(true),
            );
        })
        .build_ui_state(|ui, host: &mut Host| host.show(ui), host)
}

fn click(h: &mut Harness<'_, Host>, label: &str) {
    h.get_by_role_and_label(Role::Button, label).click();
    h.run_steps(5);
}

fn escape(h: &mut Harness<'_, Host>) {
    h.key_press(Key::Escape);
    h.run_steps(5);
}

/// Press Escape and run the one pass that sees it.
fn escape_pass(h: &mut Harness<'_, Host>) {
    h.input_mut().events.push(Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    });
    h.step();
}

#[test]
fn unrelated_foreground_panels_receive_the_click_and_dismiss_popover() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        for before in [false, true] {
            let mut h = harness(
                Host {
                    outside_before: Some(before),
                    ..Default::default()
                },
                mode,
                scale,
            );
            click(&mut h, "Open filters");
            assert!(h.state().panel.open);
            let panel = h.get_by_role_and_label(Role::Dialog, "Filters").rect();
            let outside = h.get_by_role_and_label(Role::Button, "Outside action");
            assert!(!panel.intersects(outside.rect()));

            click(&mut h, "Outside action");
            assert_eq!(h.state().outside_clicks, 1);
            assert!(!h.state().panel.open, "{mode:?} at {scale}x");
            assert_eq!(h.state().panel.dismissals, [PopoverDismissal::Outside]);
            assert!(
                h.get_by_role_and_label(Role::Button, "Outside action")
                    .is_focused()
            );
        }
    }
}

#[test]
fn host_owned_child_popup_takes_escape_before_popover_and_modal() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        for modal_open in [None, Some(true)] {
            let mut h = harness(
                Host {
                    modal_open,
                    ..Default::default()
                },
                mode,
                scale,
            );
            click(&mut h, "Open filters");
            click(&mut h, "Open choices");
            assert!(h.state().panel.child_open);
            assert!(h.query_by_label("Choice list").is_some());

            escape(&mut h);
            assert!(!h.state().panel.child_open);
            assert!(h.query_by_label("Choice list").is_none());
            assert!(h.state().panel.open, "{mode:?} at {scale}x");
            assert!(h.state().panel.dismissals.is_empty());
            assert_eq!(h.state().modal_open, modal_open);

            escape(&mut h);
            assert!(!h.state().panel.open);
            assert_eq!(h.state().panel.dismissals, [PopoverDismissal::Escape]);
            assert_eq!(h.state().modal_open, modal_open);

            if modal_open.is_some() {
                escape(&mut h);
                assert_eq!(h.state().modal_open, Some(false));
            }
        }
    }
}

#[test]
fn an_ordinary_area_rendered_by_content_does_not_intercept_escape() {
    let host = Host {
        panel: Panel {
            show_note: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut h = harness(host, Mode::Light, 1.0);
    click(&mut h, "Open filters");
    assert!(h.query_by_label("Filter note").is_some());

    // The note is no popup, so the pass that sees Escape closes the panel.
    escape_pass(&mut h);
    assert!(!h.state().panel.open);
    assert_eq!(h.state().panel.dismissals, [PopoverDismissal::Escape]);
}

#[test]
fn an_egui_popup_drawn_outside_the_content_is_not_a_child() {
    for before in [true, false] {
        let host = Host {
            outside_before: Some(before),
            outside_popup: true,
            ..Default::default()
        };
        let mut h = harness(host, Mode::Light, 1.0);
        click(&mut h, "Open filters");
        assert!(h.state().panel.open);

        click(&mut h, "Outside action");
        assert_eq!(h.state().outside_clicks, 1);
        assert!(!h.state().panel.open, "drawn before: {before}");
        assert_eq!(h.state().panel.dismissals, [PopoverDismissal::Outside]);
    }
}

#[test]
fn a_panel_covering_the_trigger_or_the_surface_takes_the_click() {
    for (covered, role) in [("Open filters", Role::Button), ("Filters", Role::Dialog)] {
        let mut h = harness(Host::default(), Mode::Light, 1.0);
        click(&mut h, "Open filters");
        let below = h.get_by_role_and_label(role, covered).rect();
        // Shown after the surface, so the panel is in front of it.
        h.state_mut().outside_at = Some(below.left_top());
        h.state_mut().outside_before = Some(false);
        h.run_steps(3);
        let action = h.get_by_role_and_label(Role::Button, "Outside action");
        assert!(below.contains(action.rect().center()), "{covered}");

        click(&mut h, "Outside action");
        assert_eq!(h.state().outside_clicks, 1, "{covered}");
        assert!(!h.state().panel.open, "{covered}");
        assert_eq!(h.state().panel.dismissals, [PopoverDismissal::Outside]);
    }
}

#[test]
fn a_tooltip_in_the_content_does_not_take_escape() {
    let host = Host {
        panel: Panel {
            tip: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut h = harness(host, Mode::Light, 1.0);
    click(&mut h, "Open filters");
    let anchor = h.get_by_role_and_label(Role::Button, "Open choices").rect();
    h.hover_at(anchor.center());
    h.run_steps(8);
    assert!(h.query_by_role(Role::Tooltip).is_some());

    escape_pass(&mut h);
    assert!(!h.state().panel.open);
    assert_eq!(h.state().panel.dismissals, [PopoverDismissal::Escape]);
}
