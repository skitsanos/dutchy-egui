//! The Showcase composes metric stats, charts and keyed service rows.

mod common;
use dutchy_showcase::gallery;

use dutchy_egui::{Accent, Mode, Theme};
use egui::{Event, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

#[test]
fn showcase_type_ahead_opens_the_dashboard() {
    let mut h = Harness::builder()
        .with_size([1200.0, 940.0])
        .with_theme(egui::Theme::Light)
        .with_render_cursor(false)
        .build_eframe(|cc| {
            common::install(&cc.egui_ctx, Theme::default().with_reduced_motion(true));
            gallery::Showcase {
                reduced_motion: true,
                ..Default::default()
            }
        });
    h.run();
    h.get_by_role_and_label(Role::ListBoxOption, "Overview")
        .focus();
    h.run();
    h.event(Event::Text("spark".into()));
    h.run_steps(4);
    assert_eq!(h.state().page, gallery::Page::Sparklines);
    assert_dashboard(&h, 1200.0);
    save_proof(&mut h, "sparkline-dashboard-light");
}

#[test]
fn the_dashboard_stacks_the_trends_in_a_narrow_pane() {
    let mut h = Harness::builder()
        .with_size([440.0, 1200.0])
        .with_theme(egui::Theme::Dark)
        .with_pixels_per_point(2.0)
        .with_render_cursor(false)
        .with_context_setup(|ctx| common::install(ctx, Theme::new(Accent::Orange, Mode::Dark)))
        .build_ui(gallery::dashboard::show);
    h.run();
    assert_dashboard(&h, 440.0);
    let request = h
        .get_by_role_and_label(Role::Image, "Request volume trend")
        .rect();
    let errors = h
        .get_by_role_and_label(Role::Image, "Error rate trend")
        .rect();
    assert!(errors.top() >= request.bottom());
    assert_eq!(errors.width(), request.width());
    save_proof(&mut h, "sparkline-dashboard-dark");
}

fn assert_dashboard<State>(h: &Harness<'_, State>, width: f32) {
    h.get_by_role_and_label(Role::Heading, "Service health");
    let metrics = h.get_by_role_and_label(Role::Group, "Current service metrics");
    for name in ["Request volume", "Error rate", "P95 latency"] {
        metrics.get_by_role_and_label(Role::Group, name);
        let label = format!("{name} trend");
        let trend = h.get_by_role_and_label(Role::Image, &label);
        assert!(trend.rect().right() <= width);
        assert!(
            trend
                .accesskit_node()
                .data()
                .description()
                .is_some_and(|summary| !summary.is_empty())
        );
    }
    let table = h.get_by_role_and_label(Role::Table, "Service status");
    for service in ["Atlas API", "Relay worker", "Harbor files"] {
        table.get_by_label(service);
    }
}

fn save_proof<State>(h: &mut Harness<'_, State>, filename: &str) {
    std::fs::create_dir_all(concat!(env!("CARGO_TARGET_TMPDIR"), "/visual-proof")).unwrap();
    h.render()
        .unwrap()
        .save(format!(
            "{}/visual-proof/{filename}.png",
            env!("CARGO_TARGET_TMPDIR")
        ))
        .unwrap();
}
