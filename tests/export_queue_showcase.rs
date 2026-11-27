//! The Showcase host simulates the full export job lifecycle.
#![cfg(feature = "bundled-fonts")]

mod common;
#[path = "../examples/showcase/gallery/mod.rs"]
mod gallery;

use dutchy_egui::Theme;
use egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

const FIRST: &str = "Export #1 · Evening skyline (1:1)";
const SECOND: &str = "Export #2 · Evening skyline (1:1)";

#[test]
fn failures_can_retry_and_complete_while_cancelled_jobs_leave_no_activity() {
    let mut h = Harness::builder()
        .with_size([1200.0, 1080.0])
        .with_step_dt(0.25)
        .build_eframe(|cc| {
            common::install(&cc.egui_ctx, Theme::default().with_reduced_motion(true));
            gallery::Showcase {
                page: gallery::Page::ExportWorkspace,
                reduced_motion: true,
                ..Default::default()
            }
        });
    h.run_steps(3);
    h.get_by_role_and_label(Role::CheckBox, "Simulate next export failure")
        .click();
    h.run_steps(1);
    queue(&mut h);
    assert_eq!(progress(&h, FIRST), None);
    h.run_steps(9);
    assert!(progress(&h, FIRST).is_some());
    h.run_steps(16);
    h.get_by_role_and_label(Role::Button, &format!("Retry {FIRST}"))
        .click();
    h.run_steps(4);
    h.get_by_role_and_label(Role::Button, &format!("Cancel {FIRST}"));
    open_options(&mut h);
    h.run_steps(40);
    h.get_by_role_and_label(Role::List, "Completed exports")
        .get_by_label(FIRST);
    assert!(
        h.query_by_role_and_label(Role::Button, &format!("Cancel {FIRST}"))
            .is_none()
    );

    submit(&mut h);
    assert!(
        h.get_by_role_and_label(Role::Button, "Set export options")
            .is_focused()
    );
    h.get_by_role_and_label(Role::Button, &format!("Cancel {SECOND}"))
        .click();
    h.run_steps(4);
    assert!(h.query_by_label(SECOND).is_none());
    assert!(
        h.get_by_role_and_label(Role::Button, "Set export options")
            .is_focused()
    );
}

fn queue(h: &mut Harness<'_, gallery::Showcase>) {
    open_options(h);
    submit(h);
}

fn open_options(h: &mut Harness<'_, gallery::Showcase>) {
    h.get_by_role_and_label(Role::Button, "Set export options")
        .click();
    h.run_steps(4);
}

fn submit(h: &mut Harness<'_, gallery::Showcase>) {
    h.get_by_role_and_label(Role::Button, "Queue export")
        .click();
    h.run_steps(3);
}

fn progress(h: &Harness<'_, gallery::Showcase>, title: &str) -> Option<f64> {
    h.get_by_role_and_label(Role::ProgressIndicator, &format!("Progress for {title}"))
        .accesskit_node()
        .data()
        .numeric_value()
}
