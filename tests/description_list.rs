//! DescriptionList layout, keyed focus, and clipboard actions.

mod common;

use dutchy_egui::{
    Accent, DescriptionItem, DescriptionList, Mode, Theme,
    tokens::{border, space},
};
use egui::{Key, OutputCommand, Rect, Shape, Ui, accesskit::Role, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

const PATH: &str =
    "exports/atlas/illustrations-and-print-layouts/production/press-ready.zip\nProof copies  ";
const LONG_LABEL: &str = "Distribution and print requirements";

struct Host {
    rows: Vec<DescriptionItem<'static, u8>>,
    copied: Option<u8>,
    enabled: bool,
    parent_enabled: bool,
    surface: Rect,
    /// Height of an enclosing scroll area, and the part of it on screen.
    viewport: Option<f32>,
    visible: Rect,
}

impl Default for Host {
    fn default() -> Self {
        Self {
            rows: vec![
                DescriptionItem::new(10, "Project", "North Canal Atlas"),
                DescriptionItem::new(20, LONG_LABEL, PATH).copyable(true),
                DescriptionItem::new(30, "Release ID", "atlas-2026-11").copyable(true),
            ],
            copied: None,
            enabled: true,
            parent_enabled: true,
            surface: Rect::NOTHING,
            viewport: None,
            visible: Rect::NOTHING,
        }
    }
}

impl Host {
    fn show(&mut self, ui: &mut Ui) {
        let Some(height) = self.viewport else {
            return self.list(ui);
        };
        let area = egui::ScrollArea::vertical()
            .max_height(height)
            .show(ui, |ui| self.list(ui));
        self.visible = area.inner_rect;
    }

    fn list(&mut self, ui: &mut Ui) {
        let result = ui
            .add_enabled_ui(self.parent_enabled, |ui| {
                DescriptionList::new("details", &self.rows)
                    .accessible_name("Release details")
                    .enabled(self.enabled)
                    .show(ui)
            })
            .inner;
        self.surface = result.response.rect;
        self.copied = result.copied;
    }
}

fn harness(width: f32, mode: Mode, scale: f32) -> Harness<'static, Host> {
    Harness::builder()
        .with_size([width, 500.0])
        .with_pixels_per_point(scale)
        .with_context_setup(move |ctx| common::install(ctx, Theme::new(Accent::Orange, mode)))
        .build_ui_state(|ui, host: &mut Host| host.show(ui), Host::default())
}

fn copies<'a>(h: &'a Harness<'_, Host>) -> Vec<&'a str> {
    h.output()
        .platform_output
        .commands
        .iter()
        .filter_map(|command| match command {
            OutputCommand::CopyText(value) => Some(value.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn aligns_and_wraps_labels_and_values_in_wide_and_stacked_layouts() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = harness(460.0, mode, scale);
        for width in [460.0, 226.0, 110.0] {
            h.set_size(vec2(width, 500.0)).run();
            assert_layout(&h, width);
        }
    }
}

fn assert_layout(h: &Harness<'_, Host>, width: f32) {
    h.get_by_role_and_label(Role::DescriptionList, "Release details");
    let short_label = h.get_by_role_and_label(Role::Term, "Project").rect();
    let long_label = h.get_by_role_and_label(Role::Term, LONG_LABEL).rect();
    let short_value = h
        .get_by_role_and_label(Role::Definition, "North Canal Atlas")
        .rect();
    let long_value = h.get_by_role_and_label(Role::Definition, PATH).rect();
    let copy = h
        .get_by_role_and_label(Role::Button, &format!("Copy {LONG_LABEL}"))
        .rect();
    let next = h.get_by_role_and_label(Role::Term, "Release ID").rect();
    assert_eq!(short_label.left(), long_label.left());
    assert_eq!(short_value.left(), long_value.left());
    if width == 460.0 {
        assert_eq!(short_label.top(), short_value.top());
        assert_eq!(long_label.top(), long_value.top());
        assert!(long_label.right() < long_value.left());
    } else {
        assert_eq!(long_label.left(), long_value.left());
        assert!(long_label.bottom() < long_value.top());
    }
    assert!(long_value.right() <= copy.left() || long_value.bottom() < copy.top());
    assert!(next.top() > long_value.bottom().max(copy.bottom()));
    assert!(h.state().surface.contains_rect(long_value.union(copy)));
    assert!(h.state().surface.right() <= width);

    let galleys = common::galleys(&h.output().shapes);
    for source in [LONG_LABEL, PATH] {
        let galley = galleys.iter().find(|g| g.job.text == source).unwrap();
        assert!(
            galley.rows.len() > 1,
            "{source} should wrap at {width} points"
        );
    }
}

#[test]
fn copies_only_opted_in_values_and_reports_the_key_once() {
    let mut h = harness(460.0, Mode::Light, 1.0);
    h.run();
    assert!(
        h.query_by_role_and_label(Role::Button, "Copy Project")
            .is_none()
    );
    h.get_by_role_and_label(Role::Definition, PATH).click();
    h.step();
    assert!(copies(&h).is_empty());
    assert_eq!(h.state().copied, None);

    h.get_by_role_and_label(Role::Button, &format!("Copy {LONG_LABEL}"))
        .click();
    h.step();
    assert_eq!(copies(&h), [PATH]);
    assert_eq!(h.state().copied, Some(20));
    h.step();
    assert!(copies(&h).is_empty());
    assert_eq!(h.state().copied, None);

    h.get_by_role_and_label(Role::Button, "Copy Release ID")
        .click_accesskit();
    h.step();
    assert_eq!(copies(&h), ["atlas-2026-11"]);
    assert_eq!(h.state().copied, Some(30));
}

#[test]
fn tab_stops_follow_copy_buttons_and_keep_their_key_after_reflow() {
    let mut h = harness(460.0, Mode::Dark, 2.0);
    h.run();
    h.key_press(Key::Tab);
    h.run();
    assert!(
        h.get_by_role_and_label(Role::Button, &format!("Copy {LONG_LABEL}"))
            .is_focused()
    );
    h.key_press(Key::Tab);
    h.run();
    assert!(
        h.get_by_role_and_label(Role::Button, "Copy Release ID")
            .is_focused()
    );

    h.state_mut().rows.swap(0, 2);
    h.set_size(vec2(226.0, 500.0)).run();
    assert!(
        h.get_by_role_and_label(Role::Button, "Copy Release ID")
            .is_focused()
    );
    h.key_down(Key::Enter);
    h.step();
    assert_eq!(copies(&h), ["atlas-2026-11"]);
    assert_eq!(h.state().copied, Some(30));
    h.key_up(Key::Enter);
    h.step();
    assert_no_copy(&h);
}

#[test]
fn disabling_the_list_or_its_parent_blocks_all_copy_actions() {
    let mut h = harness(460.0, Mode::Light, 1.0);
    for (enabled, parent_enabled) in [(false, true), (true, false)] {
        h.state_mut().enabled = true;
        h.state_mut().parent_enabled = true;
        h.run();
        h.get_by_role_and_label(Role::Button, "Copy Release ID")
            .focus();
        h.run();
        h.state_mut().enabled = enabled;
        h.state_mut().parent_enabled = parent_enabled;
        h.run();
        let copy = h.get_by_role_and_label(Role::Button, "Copy Release ID");
        assert!(copy.accesskit_node().is_disabled());
        copy.click_accesskit();
        h.step();
        assert_no_copy(&h);

        h.get_by_role_and_label(Role::Button, "Copy Release ID")
            .click();
        h.step();
        assert_no_copy(&h);

        h.key_down(Key::Enter);
        h.step();
        assert_no_copy(&h);
        h.key_up(Key::Enter);
        h.step();
    }
}

fn assert_no_copy(h: &Harness<'_, Host>) {
    assert!(copies(h).is_empty());
    assert_eq!(h.state().copied, None);
}

#[test]
fn a_copy_button_sits_beside_its_value_until_the_row_is_too_narrow() {
    let mut h = harness(460.0, Mode::Light, 1.0);
    for (width, beside) in [(460.0, true), (226.0, true), (110.0, false)] {
        h.set_size(vec2(width, 500.0)).run();
        let value = h
            .get_by_role_and_label(Role::Definition, "atlas-2026-11")
            .rect();
        let copy = h
            .get_by_role_and_label(Role::Button, "Copy Release ID")
            .rect();
        if beside {
            assert_eq!(copy.top(), value.top(), "at {width} points");
            assert!(copy.left() >= value.right(), "at {width} points");
        } else {
            assert!(copy.top() > value.bottom(), "at {width} points");
        }
        assert!(copy.right() <= h.state().surface.right());
    }
}

#[test]
fn text_is_clipped_to_its_own_column() {
    let mut h = harness(460.0, Mode::Light, 1.0);
    h.run();
    let value_left = h
        .get_by_role_and_label(Role::Definition, PATH)
        .rect()
        .left();
    let copy = h
        .get_by_role_and_label(Role::Button, &format!("Copy {LONG_LABEL}"))
        .rect();
    let label = clip_of(&h, LONG_LABEL);
    let value = clip_of(&h, PATH);
    assert!(label.right() < value_left, "{label:?}");
    assert_eq!(value.left(), value_left);
    assert!(value.right() < copy.left(), "{value:?}");
}

/// The clip rectangle of the painted text whose source is `text`.
fn clip_of(h: &Harness<'_, Host>, text: &str) -> Rect {
    fn paints(shape: &Shape, text: &str) -> bool {
        match shape {
            Shape::Text(shape) => shape.galley.job.text == text,
            Shape::Vec(shapes) => shapes.iter().any(|shape| paints(shape, text)),
            _ => false,
        }
    }
    h.output()
        .shapes
        .iter()
        .find(|clipped| paints(&clipped.shape, text))
        .unwrap()
        .clip_rect
}

#[test]
fn a_focused_copy_button_scrolls_into_view() {
    let mut h = harness(460.0, Mode::Light, 1.0);
    h.state_mut().viewport = Some(60.0);
    h.run();
    let hidden = h
        .get_by_role_and_label(Role::Button, "Copy Release ID")
        .rect();
    assert!(!h.state().visible.intersects(hidden));

    h.key_press(Key::Tab);
    h.run();
    h.key_press(Key::Tab);
    h.run();
    let copy = h.get_by_role_and_label(Role::Button, "Copy Release ID");
    assert!(copy.is_focused());
    assert!(
        h.state().visible.contains_rect(copy.rect()),
        "{:?} outside {:?}",
        copy.rect(),
        h.state().visible
    );
}

#[test]
fn rows_keep_their_padding_on_both_sides_of_a_divider() {
    let mut h = harness(460.0, Mode::Light, 1.0);
    h.run();
    let first = h
        .get_by_role_and_label(Role::Definition, "North Canal Atlas")
        .rect();
    let second = h.get_by_role_and_label(Role::Term, LONG_LABEL).rect();
    let gap = second.top() - first.bottom();
    assert!(
        (gap - (2.0 * space::SM + border::THIN)).abs() < 0.01,
        "{gap}"
    );

    let last = h
        .get_by_role_and_label(Role::Button, "Copy Release ID")
        .rect();
    let below = h.state().surface.bottom() - last.bottom();
    assert!((below - (space::SM + border::THIN)).abs() < 0.01, "{below}");
}
