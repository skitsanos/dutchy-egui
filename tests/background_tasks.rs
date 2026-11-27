//! Background task geometry, host requests, and keyed focus.

mod common;

use dutchy_egui::{
    Accent, BackgroundTask, BackgroundTaskRequest, BackgroundTaskStatus, BackgroundTasks, Button,
    Mode, Theme,
    tokens::{border, space},
};
use egui::{
    Event, Key, Modifiers, Rect, Ui,
    accesskit::{Action, ActionRequest, Role},
    vec2,
};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

struct Host {
    items: Vec<BackgroundTask<'static, u8>>,
    requests: Vec<BackgroundTaskRequest<u8>>,
    accept: bool,
    enabled: bool,
    inherited: bool,
    surface: Rect,
    /// Height of an enclosing scroll area, and the part of it on screen.
    viewport: Option<f32>,
    visible: Rect,
}

impl Default for Host {
    fn default() -> Self {
        Self {
            items: vec![
                BackgroundTask::new(10, "Prepare archive", BackgroundTaskStatus::Running(None)),
                BackgroundTask::new(
                    20,
                    "Build preview",
                    BackgroundTaskStatus::Running(Some(37.0)),
                ),
                BackgroundTask::new(
                    30,
                    "Save thumbnail",
                    BackgroundTaskStatus::Failed("The output directory is unavailable.".into()),
                ),
            ],
            requests: Vec::new(),
            accept: false,
            enabled: true,
            inherited: true,
            surface: Rect::NOTHING,
            viewport: None,
            visible: Rect::NOTHING,
        }
    }
}

impl Host {
    fn show(&mut self, ui: &mut Ui) {
        let start = ui.add(Button::new("New export"));
        let Some(height) = self.viewport else {
            return self.list(ui, start.id);
        };
        let area = egui::ScrollArea::vertical()
            .max_height(height)
            .show(ui, |ui| self.list(ui, start.id));
        self.visible = area.inner_rect;
    }

    fn list(&mut self, ui: &mut Ui, start: egui::Id) {
        let result = ui
            .add_enabled_ui(self.inherited, |ui| {
                BackgroundTasks::new("tasks", &self.items)
                    .accessible_name("Export jobs")
                    .empty_focus(start)
                    .enabled(self.enabled)
                    .show(ui)
            })
            .inner;
        self.surface = result.response.rect;
        for request in result.requests {
            if self.accept && request == BackgroundTaskRequest::Cancel(10) {
                self.items.remove(0);
            }
            self.requests.push(request);
        }
    }
}

fn harness(width: f32, mode: Mode, scale: f32) -> Harness<'static, Host> {
    Harness::builder()
        .with_size([width, 640.0])
        .with_pixels_per_point(scale)
        .with_context_setup(move |ctx| {
            common::install(
                ctx,
                Theme::new(Accent::Orange, mode).with_reduced_motion(true),
            )
        })
        .build_ui_state(|ui, host: &mut Host| host.show(ui), Host::default())
}

#[test]
fn status_and_action_requests_are_keyed_and_host_owned() {
    let mut h = harness(570.0, Mode::Light, 1.0);
    h.run();
    let list = h.get_by_role_and_label(Role::List, "Export jobs");
    assert_eq!(list.query_all_by_role(Role::ListItem).count(), 3);
    let progress =
        list.get_by_role_and_label(Role::ProgressIndicator, "Progress for Build preview");
    assert_eq!(progress.accesskit_node().data().numeric_value(), Some(37.0));
    let unknown =
        list.get_by_role_and_label(Role::ProgressIndicator, "Progress for Prepare archive");
    assert_eq!(unknown.accesskit_node().data().numeric_value(), None);
    list.get_by_label("The output directory is unavailable.");
    list.get_by_role_and_label(Role::Button, "Cancel Build preview")
        .click();
    h.run();
    list_request(&h, &[BackgroundTaskRequest::Cancel(20)]);
    assert_eq!(h.state().items.len(), 3);
    h.get_by_role_and_label(Role::Button, "Retry Save thumbnail")
        .click_accesskit();
    h.run();
    list_request(
        &h,
        &[
            BackgroundTaskRequest::Cancel(20),
            BackgroundTaskRequest::Retry(30),
        ],
    );
}

fn list_request(h: &Harness<'_, Host>, expected: &[BackgroundTaskRequest<u8>]) {
    assert_eq!(h.state().requests, expected);
}

#[test]
fn action_focus_tracks_identity_across_reflow_and_recovers_after_removal() {
    let mut h = harness(570.0, Mode::Dark, 2.0);
    h.run();
    h.get_by_role_and_label(Role::Button, "Cancel Prepare archive")
        .focus();
    h.run();
    h.state_mut().items.swap(0, 1);
    h.set_size(vec2(184.0, 640.0)).run();
    assert!(
        h.get_by_role_and_label(Role::Button, "Cancel Prepare archive")
            .is_focused()
    );
    h.state_mut().items.swap(0, 1);
    h.state_mut().accept = true;
    h.run();
    h.key_press(Key::Enter);
    h.run();
    list_request(&h, &[BackgroundTaskRequest::Cancel(10)]);
    assert!(h.query_by_label("Cancel Prepare archive").is_none());
    assert!(
        h.get_by_role_and_label(Role::Button, "Cancel Build preview")
            .is_focused()
    );
}

#[test]
fn disabled_groups_and_rows_reject_activation() {
    let mut h = harness(570.0, Mode::Light, 1.0);
    for (enabled, inherited, row) in [
        (false, true, true),
        (true, false, true),
        (true, true, false),
    ] {
        h.state_mut().enabled = enabled;
        h.state_mut().inherited = inherited;
        h.state_mut().items[0] =
            BackgroundTask::new(10, "Prepare archive", BackgroundTaskStatus::Running(None))
                .action_enabled(row);
        h.run();
        let cancel = h.get_by_role_and_label(Role::Button, "Cancel Prepare archive");
        assert!(cancel.accesskit_node().is_disabled());
        cancel.click();
        cancel.click_accesskit();
        h.run();
        list_request(&h, &[]);
    }
}

#[test]
fn actions_fit_wide_and_stacked_rows_at_multiple_themes_and_scales() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = harness(580.0, mode, scale);
        for width in [580.0, 180.0] {
            h.set_size(vec2(width, 640.0)).run();
            let action = h
                .get_by_role_and_label(Role::Button, "Cancel Build preview")
                .rect();
            let progress = h
                .get_by_role_and_label(Role::ProgressIndicator, "Progress for Build preview")
                .rect();
            assert!(
                h.state().surface.right() <= width,
                "{:?}",
                h.state().surface
            );
            assert!(h.state().surface.contains_rect(action.union(progress)));
            assert!(!action.intersects(progress));
            if width < 200.0 {
                assert!(action.top() >= progress.bottom());
            } else {
                assert!(action.left() >= progress.right());
            }
        }
    }
}

fn repeat(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: true,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn a_held_key_requests_once_and_an_assistive_click_still_arrives() {
    let mut h = harness(580.0, Mode::Light, 1.0);
    h.run();
    h.get_by_role_and_label(Role::Button, "Retry Save thumbnail")
        .focus();
    h.run();
    h.key_down(Key::Enter);
    h.run_steps(2);
    assert_eq!(h.state().requests, [BackgroundTaskRequest::Retry(30)]);
    for _ in 0..3 {
        h.event(repeat(Key::Enter));
        h.run_steps(2);
    }
    assert_eq!(h.state().requests, [BackgroundTaskRequest::Retry(30)]);

    // The key is still repeating when assistive technology clicks another action.
    let (target_node, target_tree) = h
        .get_by_role_and_label(Role::Button, "Cancel Build preview")
        .accesskit_node()
        .locate();
    h.input_mut().events = vec![
        repeat(Key::Enter),
        Event::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            target_node,
            target_tree,
            data: None,
        }),
    ];
    h.run_steps(2);
    assert_eq!(
        h.state().requests,
        [
            BackgroundTaskRequest::Retry(30),
            BackgroundTaskRequest::Cancel(20)
        ]
    );
}

#[test]
fn rows_are_positioned_list_items_and_stop_growing_at_the_width_cap() {
    let mut h = harness(900.0, Mode::Light, 1.0);
    h.run();
    let rows: Vec<_> = h.query_all_by_role(Role::ListItem).collect();
    assert_eq!(rows.len(), 3);
    for (index, row) in rows.iter().enumerate() {
        assert_eq!(row.accesskit_node().position_in_set(), Some(index));
        assert_eq!(row.accesskit_node().size_of_set(), Some(3));
    }
    let capped = h.state().surface.width();
    assert!(
        capped <= 640.0 + 2.0 * (space::MD + border::THIN),
        "{capped}"
    );
    h.set_size(vec2(1200.0, 640.0)).run();
    assert_eq!(h.state().surface.width(), capped);
}

#[test]
fn a_focused_action_scrolls_into_view() {
    let mut h = harness(580.0, Mode::Light, 1.0);
    h.state_mut().viewport = Some(80.0);
    h.run();
    let hidden = h
        .get_by_role_and_label(Role::Button, "Retry Save thumbnail")
        .rect();
    assert!(!h.state().visible.intersects(hidden));
    h.get_by_role_and_label(Role::Button, "Retry Save thumbnail")
        .focus();
    h.run_steps(3);
    let action = h
        .get_by_role_and_label(Role::Button, "Retry Save thumbnail")
        .rect();
    assert!(
        h.state().visible.contains_rect(action),
        "{action:?} outside {:?}",
        h.state().visible
    );
}
