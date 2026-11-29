//! Sparkline semantics and geometry through the public widget API.

mod common;

use dutchy_egui::{
    Accent, Mode, Sparkline, Theme,
    tokens::{border, metrics},
};
use egui::{Key, Rect, Shape, Ui, accesskit::Role, epaint::PathShape};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

const NAME: &str = "Hourly request volume";

struct Host {
    samples: Vec<f64>,
    summary: &'static str,
    rect: Rect,
}

fn chart(mode: Mode, scale: f32, width: f32, samples: Vec<f64>) -> Harness<'static, Host> {
    Harness::builder()
        .with_context_setup(move |ctx| common::install(ctx, Theme::new(Accent::Orange, mode)))
        .with_pixels_per_point(scale)
        .with_size([width, 200.0])
        .build_ui_state(
            |ui: &mut Ui, host: &mut Host| {
                let _ = ui.button("Previous range");
                let available = ui.available_width();
                let rect = ui
                    .add(Sparkline::new(&host.samples, NAME, host.summary).width(200.0))
                    .rect;
                assert!(rect.width() <= available && rect.width() <= 200.0);
                host.rect = rect;
                let _ = ui.button("Next range");
            },
            Host {
                samples,
                summary: "Request volume rose over the last hour.",
                rect: Rect::NOTHING,
            },
        )
}

#[test]
fn the_named_image_tracks_host_data_and_leaves_tab_order_to_controls() {
    let mut h = chart(Mode::Light, 1.0, 300.0, vec![1.0, 8.0]);
    h.run();
    let image = h.get_by_role_and_label(Role::Image, NAME);
    let identity = image.accesskit_node().locate();
    assert_eq!(
        image.accesskit_node().data().description(),
        Some(h.state().summary)
    );

    h.get_by_role_and_label(Role::Button, "Previous range")
        .focus();
    h.run();
    h.key_press(Key::Tab);
    h.run();
    assert!(
        h.get_by_role_and_label(Role::Button, "Next range")
            .is_focused()
    );

    h.state_mut().samples.clear();
    h.state_mut().summary = "No sample has arrived for this range.";
    h.run();
    let image = h.get_by_role_and_label(Role::Image, NAME).accesskit_node();
    assert_eq!(image.locate(), identity);
    assert_eq!(image.data().description(), Some(h.state().summary));
    assert_eq!(h.query_all_by_role(Role::Image).count(), 1);
    assert!(paths(&h).is_empty());
    assert!(markers(&h).is_empty());
}

#[test]
fn flat_single_point_and_missing_series_keep_their_shape_at_narrow_widths() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = chart(mode, scale, 126.0, vec![4.0; 3]);
        h.run();
        let rect = h.state().rect;
        assert_eq!(rect.height(), metrics::SPARKLINE_HEIGHT);
        let flat = &paths(&h)[0].points;
        assert_eq!(flat.len(), 3);
        assert!(
            flat.iter()
                .all(|point| rect.contains(*point) && point.y == rect.center().y)
        );

        h.state_mut().samples = vec![4.0];
        h.run();
        assert!(paths(&h).is_empty());
        assert_eq!(markers(&h)[0].center(), rect.center());

        h.state_mut().samples = vec![2.0, 1.0, f64::NAN, 3.0, 6.0, f64::INFINITY, 5.0];
        h.run();
        let paths = paths(&h);
        assert_eq!(paths.len(), 2);
        assert_eq!(markers(&h).len(), 1);
        assert!(rect.contains_rect(markers(&h)[0]));
        // Each value keeps its sample position, and only finite values
        // (1 to 6 here) set the vertical range.
        let drawn = [
            paths[0].points.as_slice(),
            paths[1].points.as_slice(),
            &[markers(&h)[0].center()],
        ]
        .concat();
        let expected = [(0, 2.0), (1, 1.0), (3, 3.0), (4, 6.0), (6, 5.0)];
        assert_eq!(drawn.len(), expected.len());
        for (point, (index, value)) in drawn.iter().zip(expected) {
            let at = sample_point(rect, 7, index, (value - 1.0) / 5.0);
            assert!((*point - at).length() < 0.01, "{point:?} != {at:?}");
        }
    }
}

#[test]
fn gaps_inside_a_pixel_column_do_not_multiply_shapes() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        // A finite value with a missing neighbour throughout, then one with
        // every third sample missing.
        for period in [2, 3] {
            let samples = (0..20_000)
                .map(|i| match i % period {
                    0 if period == 2 => f64::NAN,
                    2 => f64::NAN,
                    _ => (i % 7) as f64,
                })
                .collect();
            let mut h = chart(mode, scale, 126.0, samples);
            h.run();
            let plot = h.state().rect.shrink(metrics::SPARKLINE_MARKER / 2.0);
            let pixel_columns = (plot.width() * scale).ceil() as usize;
            let paths = paths(&h);
            assert_eq!(paths.len(), 1, "period {period}");
            assert!(markers(&h).is_empty(), "period {period}");
            assert!(paths[0].points.len() <= 4 * pixel_columns);
        }

        // A gap wider than a pixel column still breaks the line.
        let mut samples = vec![1.0; 10_000];
        samples[4_000..6_000].fill(f64::NAN);
        let mut h = chart(mode, scale, 126.0, samples);
        h.run();
        assert_eq!(paths(&h).len(), 2);
    }
}

#[test]
fn empty_pixel_columns_break_the_line_just_above_the_thinning_threshold() {
    for (mode, scale, count) in [(Mode::Light, 1.0, 198), (Mode::Dark, 2.0, 394)] {
        let mut samples = vec![1.0; count];
        let first_missing = count / 2;
        samples[first_missing..first_missing + 2].fill(f64::NAN);
        let mut h = chart(mode, scale, 300.0, samples);
        h.run();

        let rect = h.state().rect;
        let plot = rect.shrink(metrics::SPARKLINE_MARKER / 2.0);
        assert_eq!(count, (plot.width() * scale) as usize + 2);
        let before = sample_point(rect, count, first_missing - 1, 0.5);
        let after = sample_point(rect, count, first_missing + 2, 0.5);
        assert_eq!((after.x * scale).floor() - (before.x * scale).floor(), 3.0);

        let segments = paths(&h);
        assert_eq!(segments.len(), 2, "two empty columns must break the line");
        assert!(segments[0].points.last().unwrap().distance(before) < 0.01);
        assert!(segments[1].points[0].distance(after) < 0.01);
        assert!(markers(&h).is_empty());
    }
}

#[test]
fn missing_samples_break_the_line_in_a_four_times_zoomed_scene() {
    const ZOOM: f32 = 4.0;
    // The 784-pixel plot is sparse with 400 samples and dense with 786.
    for (count, missing) in [(400, 99..100), (786, 393..395)] {
        let mut samples = vec![1.0; count];
        samples[missing.clone()].fill(f64::NAN);
        let mut h = Harness::builder()
            .with_size([1024.0, 400.0])
            .with_pixels_per_point(1.0)
            .with_context_setup(|ctx| common::install(ctx, Theme::default()))
            .build_ui_state(
                move |ui, screen_plot| {
                    let mut view = Rect::from_min_size(
                        egui::Pos2::ZERO,
                        ui.available_size_before_wrap() / ZOOM,
                    );
                    egui::Scene::new()
                        .zoom_range(0.25..=ZOOM)
                        .show(ui, &mut view, |ui| {
                            let response = ui.add(
                                Sparkline::new(&samples, NAME, "Missing samples").width(200.0),
                            );
                            let transform =
                                ui.ctx().layer_transform_to_global(ui.layer_id()).unwrap();
                            assert_eq!(transform.scaling, ZOOM);
                            *screen_plot =
                                transform * response.rect.shrink(metrics::SPARKLINE_MARKER / 2.0);
                        });
                },
                Rect::NOTHING,
            );
        h.run();

        let plot = *h.state();
        assert_eq!(plot.width(), 784.0);
        let stroke = egui::epaint::PathStroke::new(
            border::STANDARD * ZOOM,
            Theme::from_context(&h.ctx).palette.foreground,
        );
        let segments: Vec<_> = h
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                Shape::Path(path) if path.stroke == stroke => Some(&path.points),
                _ => None,
            })
            .collect();
        assert_eq!(
            segments.len(),
            2,
            "the visible gap must break the line at {count} samples"
        );
        let x_at = |index: usize| egui::lerp(plot.x_range(), index as f32 / (count - 1) as f32);
        assert!((segments[0].last().unwrap().x - x_at(missing.start - 1)).abs() < 0.01);
        assert!((segments[1][0].x - x_at(missing.end)).abs() < 0.01);
    }
}

#[test]
fn a_complete_series_one_pixel_apart_stays_one_line_at_fractional_scales() {
    // With one sample per physical pixel, rounding can skip a column even
    // though no sample is missing. The plot is pixel-aligned at 1.5× and 3×
    // for half or all of these widths.
    for scale in [1.5, 3.0] {
        for width in (120..=330).step_by(7) {
            let mut h = chart(Mode::Light, scale, width as f32, vec![1.0, 2.0]);
            h.run();
            let plot = h.state().rect.shrink(metrics::SPARKLINE_MARKER / 2.0);
            let count = (plot.width() * scale) as usize + 1;
            h.state_mut().samples = (0..count).map(|i| (i % 5) as f64).collect();
            h.run();
            assert_eq!(paths(&h).len(), 1, "scale {scale}, width {width}");
            assert!(markers(&h).is_empty(), "scale {scale}, width {width}");
        }
    }
}

#[test]
fn dense_series_keep_one_group_per_physical_pixel() {
    for scale in [1.25, 2.0] {
        let samples = (0..20_000).map(|i| (i % 7) as f64).collect();
        let mut h = chart(Mode::Dark, scale, 126.0, samples);
        h.run();
        let plot = h.state().rect.shrink(metrics::SPARKLINE_MARKER / 2.0);
        let points = &paths(&h)[0].points;
        // More points than four per logical point: the groups follow pixels.
        assert!(points.len() > 4 * plot.width().ceil() as usize);
        let first_column = (plot.left() * scale).floor();
        let last_column = (plot.right() * scale).ceil() - 1.0;
        let mut counts = vec![0; (last_column - first_column) as usize + 1];
        for point in points {
            let column = (point.x * scale).floor().min(last_column);
            counts[(column - first_column) as usize] += 1;
        }
        assert!(counts.iter().all(|&count| count <= 4), "{counts:?}");
    }
}

#[test]
fn width_ignores_non_finite_points_and_falls_back_without_a_bound() {
    let mut h = Harness::builder()
        .with_size([300.0, 400.0])
        .with_context_setup(|ctx| common::install(ctx, Theme::default()))
        .build_ui_state(
            |ui: &mut Ui, widths: &mut Vec<f32>| {
                let samples = [1.0, 2.0];
                let full = ui.available_width();
                widths.clear();
                widths.push(full);
                for points in [f32::NAN, f32::INFINITY, -5.0] {
                    let chart = Sparkline::new(&samples, NAME, "s").width(points);
                    widths.push(ui.add(chart).rect.width());
                }
                let unbounded =
                    Rect::from_min_size(ui.cursor().min, egui::vec2(f32::INFINITY, 80.0));
                ui.scope_builder(egui::UiBuilder::new().max_rect(unbounded), |ui| {
                    assert!(ui.available_width().is_infinite());
                    widths.push(ui.add(Sparkline::new(&samples, NAME, "s")).rect.width());
                });
            },
            Vec::new(),
        );
    h.run();
    let widths = h.state();
    assert_eq!(widths[1..4], [widths[0], widths[0], 0.0]);
    assert_eq!(widths[4], metrics::SPARKLINE_WIDTH);
}

/// The centre of a sample in a chart of `len` samples, `fraction` up the plot.
fn sample_point(rect: Rect, len: usize, index: usize, fraction: f64) -> egui::Pos2 {
    let plot = rect.shrink(metrics::SPARKLINE_MARKER / 2.0);
    egui::pos2(
        egui::lerp(plot.x_range(), index as f32 / (len - 1) as f32),
        egui::lerp(plot.bottom()..=plot.top(), fraction as f32),
    )
}

#[test]
fn all_non_finite_samples_leave_the_plot_empty() {
    let mut h = chart(
        Mode::Dark,
        2.0,
        126.0,
        vec![f64::INFINITY, f64::NAN, f64::NEG_INFINITY],
    );
    h.run();
    h.get_by_role_and_label(Role::Image, NAME);
    assert!(paths(&h).is_empty());
    assert!(markers(&h).is_empty());
}

#[test]
fn dense_series_retains_spikes_and_endpoints_even_when_the_finite_span_overflows() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut samples = vec![0.0; 10_000];
        samples[100] = f64::MAX;
        samples[101] = -f64::MAX;
        let mut h = chart(mode, scale, 126.0, samples);
        h.run();
        let rect = h.state().rect;
        let plot = rect.shrink(metrics::SPARKLINE_MARKER / 2.0);
        let paths = paths(&h);
        assert_eq!(paths.len(), 1);
        let points = &paths[0].points;
        let pixel_columns = (plot.width() * scale).ceil() as usize;
        assert!(points.len() <= 4 * pixel_columns);
        assert!(points.iter().all(|point| rect.contains(*point)));
        assert_eq!(points.first().unwrap().x, plot.left());
        assert_eq!(points.last().unwrap().x, plot.right());
        let peak = points
            .iter()
            .position(|point| point.y == plot.top())
            .unwrap();
        let trough = points
            .iter()
            .position(|point| point.y == plot.bottom())
            .unwrap();
        assert!(
            peak < trough,
            "retained extremes must stay in chronological order"
        );
        assert_eq!(points[0].y, plot.center().y);
    }
}

fn paths<'a>(h: &'a Harness<'_, Host>) -> Vec<&'a PathShape> {
    let stroke = egui::epaint::PathStroke::new(
        border::STANDARD,
        Theme::from_context(&h.ctx).palette.foreground,
    );
    h.output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Path(path) if path.stroke == stroke => {
                assert_eq!(clipped.clip_rect, h.state().rect);
                Some(path)
            }
            _ => None,
        })
        .collect()
}

fn markers(h: &Harness<'_, Host>) -> Vec<Rect> {
    let ink = Theme::from_context(&h.ctx).palette.foreground;
    h.output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Rect(shape)
                if shape.fill == ink
                    && shape.rect.size() == egui::Vec2::splat(metrics::SPARKLINE_MARKER) =>
            {
                Some(shape.rect)
            }
            _ => None,
        })
        .collect()
}
