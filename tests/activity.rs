//! Activity presentation, ordered list semantics, and narrow rendering.

mod common;

use dutchy_egui::{
    Accent, Activity, ActivityItem, Mode, StatusTone, Theme,
    tokens::{border, space},
};
use egui::{Rect, Shape, Ui, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

const TITLE: &str = "Distribution and print requirements updated";
const DETAILS: &str =
    "The archive includes original illustrations and the full press-ready production notes.";

struct Host {
    entries: Vec<ActivityItem<'static, u8>>,
    timeline: bool,
    surface: Rect,
}

impl Default for Host {
    fn default() -> Self {
        Self {
            entries: vec![
                ActivityItem::new(1, TITLE, "14:32")
                    .description(DETAILS)
                    .tone(StatusTone::Info),
                ActivityItem::new(2, "Workspace archived", "12:10").tone(StatusTone::Success),
                ActivityItem::new(3, "Draft created", "11:00"),
            ],
            timeline: false,
            surface: Rect::NOTHING,
        }
    }
}

fn harness(width: f32, mode: Mode, scale: f32) -> Harness<'static, Host> {
    Harness::builder()
        .with_size([width, 680.0])
        .with_pixels_per_point(scale)
        .with_context_setup(move |ctx| common::install(ctx, Theme::new(Accent::Orange, mode)))
        .build_ui_state(
            |ui: &mut Ui, host: &mut Host| {
                host.surface = Activity::new("activity", &host.entries)
                    .accessible_name("Workspace activity")
                    .timeline(host.timeline)
                    .show(ui)
                    .rect;
            },
            Host::default(),
        )
}

#[test]
fn feed_has_stable_ordered_entries_and_no_action_targets() {
    let mut h = harness(440.0, Mode::Light, 1.0);
    h.run();
    h.get_by_role_and_label(Role::List, "Workspace activity");
    let rows: Vec<_> = h.query_all_by_role(Role::ListItem).collect();
    assert_eq!(rows.len(), 3);
    for (index, row) in rows.iter().enumerate() {
        assert_eq!(row.accesskit_node().position_in_set(), Some(index));
        assert_eq!(row.accesskit_node().size_of_set(), Some(3));
    }
    let first = rows[0].accesskit_node().locate();
    rows[0].get_by_label(TITLE);
    rows[0].get_by_label("14:32");
    rows[0].get_by_label(DETAILS);
    assert_eq!(h.query_all_by_role(Role::Button).count(), 0);
    h.state_mut().entries.reverse();
    h.run();
    let row = h.query_all_by_role(Role::ListItem).last().unwrap();
    assert_eq!(row.accesskit_node().locate(), first);
    row.get_by_label(TITLE);

    h.state_mut().entries.clear();
    h.run();
    assert_eq!(h.query_all_by_role(Role::ListItem).count(), 0);
    assert_eq!(h.state().surface.height(), 0.0);
}

#[test]
fn text_wraps_and_timeline_connects_the_toned_markers_across_themes_and_scales() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = harness(174.0, mode, scale);
        h.run();
        assert_feed_paint(&h, false);
        h.state_mut().timeline = true;
        h.run();
        assert_feed_paint(&h, true);
    }
}

fn assert_feed_paint(h: &Harness<'_, Host>, timeline: bool) {
    let surface = h.state().surface;
    assert!(
        surface.right() <= 174.0,
        "feed must fit its parent: {surface:?}"
    );
    let text = common::galleys(&h.output().shapes);
    for source in [TITLE, DETAILS] {
        let galley = text
            .iter()
            .find(|galley| galley.job.text == source)
            .unwrap();
        assert!(galley.rows.len() > 1, "{source} must wrap");
    }
    let shapes = &h.output().shapes;
    let palette = Theme::from_context(&h.ctx).palette;
    let markers: Vec<_> = shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            Shape::Rect(rect) if rect.rect.size() == egui::Vec2::splat(space::SM) => {
                Some((rect.rect, rect.fill))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        markers.iter().map(|(_, fill)| *fill).collect::<Vec<_>>(),
        [palette.info, palette.success, palette.foreground]
    );
    let connectors: Vec<_> = shapes
        .iter()
        .filter_map(|shape| match shape.shape {
            Shape::LineSegment { points, stroke }
                if points[0].x == points[1].x && stroke.color == palette.border =>
            {
                Some(points)
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        connectors.len(),
        if timeline { markers.len() - 1 } else { 0 }
    );
    for (points, pair) in connectors.iter().zip(markers.windows(2)) {
        assert_eq!(points[0], pair[0].0.center_bottom());
        assert_eq!(points[1], pair[1].0.center_top());
    }
}

#[test]
fn surface_keeps_its_edge_bar_border_entry_spacing_and_text_column() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = harness(440.0, mode, scale);
        h.run();
        let surface = h.state().surface;
        let palette = Theme::from_context(&h.ctx).palette;
        let rects: Vec<_> = h
            .output()
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                Shape::Rect(rect) => Some(rect.clone()),
                _ => None,
            })
            .collect();
        assert!(
            rects.iter().any(|rect| rect.fill == palette.foreground
                && rect.rect.min == surface.min
                && rect.rect.size() == egui::vec2(border::ACCENT, surface.height())),
            "missing the edge bar"
        );
        assert!(
            rects.iter().any(|rect| rect.stroke.color == palette.border
                && rect.stroke.width == border::THIN
                && rect.rect.width() > surface.width() - 2.0 * border::THIN - 0.01),
            "missing the surface border"
        );

        let details = h.get_by_label(DETAILS).rect();
        let next = h.get_by_label("Workspace archived").rect();
        let gap = next.top() - details.bottom();
        assert!((gap - space::LG).abs() < 0.01, "{gap}");

        let clip = h
            .output()
            .shapes
            .iter()
            .find(
                |shape| matches!(&shape.shape, Shape::Text(text) if text.galley.job.text == TITLE),
            )
            .unwrap()
            .clip_rect;
        assert_eq!(clip.left(), h.get_by_label(TITLE).rect().left());
        assert!(clip.right() <= surface.right() - space::LG, "{clip:?}");
    }
}

#[test]
fn an_entry_without_a_time_leaves_no_blank_line() {
    let mut h = harness(440.0, Mode::Light, 1.0);
    h.state_mut().entries = vec![
        ActivityItem::new(1, "Quota warning", ""),
        ActivityItem::new(2, "Draft created", "11:00"),
    ];
    h.run();
    let first = h.get_by_label("Quota warning").rect();
    let next = h.get_by_label("Draft created").rect();
    let gap = next.top() - first.bottom();
    assert!((gap - space::LG).abs() < 0.01, "{gap}");
}
