//! ThemePicker host requests, navigation, and responsive swatches.

mod common;

use dutchy_egui::{Accent, Mode, Theme, ThemePicker, ThemePreferences, tokens::space};
use egui::{
    Key, Rect, Shape, Ui,
    accesskit::{Role, Toggled},
};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

struct Host {
    preferences: ThemePreferences,
    accept: bool,
    enabled: bool,
    parent_enabled: bool,
    requests: Vec<ThemePreferences>,
    surface: Rect,
}

impl Host {
    fn show(&mut self, ui: &mut Ui) {
        let result = ui
            .add_enabled_ui(self.parent_enabled, |ui| {
                ThemePicker::new("theme", self.preferences)
                    .accessible_name("Workspace appearance")
                    .enabled(self.enabled)
                    .show(ui)
            })
            .inner;
        assert_eq!(result.response.changed(), result.requested.is_some());
        self.surface = result.response.rect;
        if let Some(next) = result.requested {
            self.requests.push(next);
            if self.accept {
                self.preferences = next;
                next.theme().apply(ui.ctx());
            }
        }
    }
}

fn harness(width: f32, mode: Mode, scale: f32) -> Harness<'static, Host> {
    let preferences = ThemePreferences::new(Accent::Orange, mode);
    Harness::builder()
        .with_size([width, 620.0])
        .with_pixels_per_point(scale)
        .with_context_setup(move |ctx| common::install(ctx, preferences.theme()))
        .build_ui_state(
            |ui, host: &mut Host| host.show(ui),
            Host {
                preferences,
                accept: true,
                enabled: true,
                parent_enabled: true,
                requests: Vec::new(),
                surface: Rect::NOTHING,
            },
        )
}

#[test]
fn only_the_host_applies_a_request() {
    let mut h = harness(640.0, Mode::Light, 1.0);
    h.state_mut().accept = false;
    h.run();
    h.get_by_role_and_label(Role::RadioButton, Accent::Blue.name())
        .click();
    h.run();
    let next = ThemePreferences::new(Accent::Blue, Mode::Light);
    assert_eq!(h.state().requests, [next]);
    assert_eq!(h.state().preferences, ThemePreferences::default());
    assert_eq!(Theme::from_context(&h.ctx), Theme::default());
    assert_eq!(
        h.get_by_role_and_label(Role::RadioButton, Accent::Orange.name())
            .accesskit_node()
            .toggled(),
        Some(Toggled::True)
    );

    h.state_mut().accept = true;
    h.get_by_role_and_label(Role::RadioButton, Accent::Blue.name())
        .click_accesskit();
    h.run();
    assert_eq!(h.state().requests, [next, next]);
    assert_eq!(Theme::from_context(&h.ctx), next.theme());
    h.get_by_role_and_label(Role::RadioButton, Accent::Blue.name())
        .click();
    h.run();
    assert_eq!(h.state().requests, [next, next]);
}

#[test]
fn keyboard_changes_each_group_without_resetting_other_settings() {
    let mut h = harness(216.0, Mode::Light, 1.0);
    h.run();
    let modes = h.get_by_role_and_label(Role::RadioGroup, "Mode");
    assert_eq!(modes.query_all_by_role(Role::RadioButton).count(), 2);
    press(&mut h, Key::Tab);
    assert!(
        h.get_by_role_and_label(Role::RadioButton, Accent::Orange.name())
            .is_focused()
    );
    press(&mut h, Key::ArrowRight);
    assert!(
        h.get_by_role_and_label(Role::RadioButton, Accent::Purple.name())
            .is_focused()
    );
    assert_eq!(h.state().preferences.accent, Accent::Purple);
    press(&mut h, Key::Tab);
    assert!(
        h.get_by_role_and_label(Role::RadioButton, "Light")
            .is_focused()
    );
    press(&mut h, Key::ArrowRight);
    assert!(
        h.get_by_role_and_label(Role::RadioButton, "Dark")
            .is_focused()
    );
    assert_eq!(h.state().preferences.mode, Mode::Dark);
    press(&mut h, Key::Tab);
    assert!(
        h.get_by_role_and_label(Role::Switch, "Reduce motion")
            .is_focused()
    );
    press(&mut h, Key::Space);
    let expected = ThemePreferences::new(Accent::Purple, Mode::Dark).with_reduced_motion(true);
    assert_eq!(h.state().preferences, expected);
    assert_eq!(h.state().requests.len(), 3);
    assert_eq!(Theme::from_context(&h.ctx), expected.theme());
    assert_eq!(
        h.get_by_role_and_label(Role::Switch, "Reduce motion")
            .accesskit_node()
            .toggled(),
        Some(Toggled::True)
    );
}

fn press(h: &mut Harness<'_, Host>, key: Key) {
    h.key_press(key);
    h.run();
}

#[test]
fn disabling_the_picker_or_its_parent_blocks_pointer_keyboard_and_accesskit() {
    let mut h = harness(640.0, Mode::Light, 1.0);
    for (enabled, parent_enabled) in [(false, true), (true, false)] {
        h.state_mut().enabled = true;
        h.state_mut().parent_enabled = true;
        h.run();
        h.get_by_role_and_label(Role::Switch, "Reduce motion")
            .focus();
        h.run();
        h.state_mut().enabled = enabled;
        h.state_mut().parent_enabled = parent_enabled;
        h.get_by_role_and_label(Role::Switch, "Reduce motion")
            .click_accesskit();
        press(&mut h, Key::Space);
        for (role, name) in [
            (Role::RadioButton, Accent::Blue.name()),
            (Role::RadioButton, "Dark"),
            (Role::Switch, "Reduce motion"),
        ] {
            let control = h.get_by_role_and_label(role, name);
            assert!(control.accesskit_node().is_disabled());
            control.click();
            control.click_accesskit();
            h.run();
        }
        assert!(h.state().requests.is_empty());
        assert_eq!(h.state().preferences, ThemePreferences::default());
    }
}

#[test]
fn named_swatches_wrap_and_fit_at_multiple_themes_and_scales() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = harness(216.0, mode, scale);
        h.run();
        h.get_by_role_and_label(Role::Group, "Workspace appearance");
        h.get_by_role_and_label(Role::RadioGroup, "Accent");
        let rect = |accent: Accent| {
            h.get_by_role_and_label(Role::RadioButton, accent.name())
                .rect()
        };
        assert!(rect(Accent::Green).top() > rect(Accent::Orange).bottom());
        assert!(h.state().surface.right() <= 216.0);
        for &accent in Accent::ALL {
            assert!(h.state().surface.contains_rect(rect(accent)));
            assert!(h.output().shapes.iter().any(|shape| matches!(&shape.shape, Shape::Rect(swatch)
                if swatch.fill == accent.color() && swatch.rect.size() == egui::Vec2::splat(space::XXL)
                && rect(accent).contains_rect(swatch.rect))), "Missing {}", accent.name());
        }
    }
}

#[test]
fn a_long_accent_name_wraps_to_two_rows_without_truncation() {
    let mut h = harness(640.0, Mode::Light, 1.0);
    h.run();
    let name = Accent::Green.name();
    let label = common::galleys(&h.output().shapes)
        .into_iter()
        .find(|galley| galley.job.text == name)
        .unwrap();
    assert_eq!(label.rows.len(), 2);
    assert!(!label.elided);
}
