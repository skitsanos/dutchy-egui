//! Exercise the Showcase pane without relying on any editor layout or estimates.
use super::{Accent, Harness, Mode, Theme, common, gallery};
use egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, Rect, TouchPhase, vec2};

struct Pane {
    viewport: Rect,
    first: Rect,
    last: Rect,
}

fn pane(mode: Mode, scale: f32) -> Harness<'static, Pane> {
    let mut h = Harness::builder()
        .with_size([720., 540.])
        .with_step_dt(1.0 / 60.0)
        .with_pixels_per_point(scale)
        .with_context_setup(move |ctx| common::install(ctx, Theme::new(Accent::Orange, mode)))
        .build_ui_state(
            |ui, state: &mut Pane| {
                let area = gallery::page_scroll(ui, gallery::Page::Overview).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    state.first = ui.label("Start").rect;
                    ui.add_space(128_000.);
                    state.last = ui.label("End").rect;
                });
                state.viewport = area.inner_rect;
            },
            Pane {
                viewport: Rect::NOTHING,
                first: Rect::NOTHING,
                last: Rect::NOTHING,
            },
        );
    h.run();
    h.hover_at(h.state().viewport.center());
    h.run_steps(2);
    h.input_mut().events.push(wheel(TouchPhase::Start, 0.));
    h
}

fn wheel(phase: TouchPhase, delta: f32) -> Event {
    Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        phase,
        source: MouseWheelSource::Trackpad,
        delta: vec2(0., delta),
        modifiers: Modifiers::NONE,
    }
}

fn trackpad(h: &mut Harness<'_, Pane>, delta: f32) {
    h.input_mut().events.push(wheel(TouchPhase::Move, delta));
    // The wheel moves the content on the next layout. No End event follows.
    h.run_steps(2);
}

#[test]
fn extreme_trackpad_moves_keep_both_edges_visible_without_end() {
    for (mode, scale) in [(Mode::Light, 1.), (Mode::Dark, 2.)] {
        let mut h = pane(mode, scale);
        trackpad(&mut h, -120_000.);
        assert!(h.state().first.top() < -119_000.);
        trackpad(&mut h, 190_500.);
        assert!(
            h.state().viewport.intersects(h.state().first),
            "{:?}",
            h.state().first
        );
        trackpad(&mut h, -190_500.);
        assert!(
            h.state().viewport.intersects(h.state().last),
            "{:?}",
            h.state().last
        );
        h.run_steps(4);
        assert!(h.state().viewport.intersects(h.state().last));
        let end = h.state().last.bottom();
        trackpad(&mut h, 48.);
        assert!(
            (h.state().last.bottom() - end - 48.).abs() < 1.,
            "end {end} now {}",
            h.state().last.bottom()
        );
    }
}

#[test]
fn small_trackpad_moves_keep_native_elastic_feedback() {
    let mut h = pane(Mode::Light, 1.);
    let start = h.state().first.top();
    trackpad(&mut h, 40.);
    let stretch = h.state().first.top() - start;
    assert!(stretch > 0. && stretch < 40., "{stretch}");
}
