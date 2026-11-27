use crate::{
    Button, ButtonVariant, ColumnWidth, ControlSize, Progress, ProgressSize, Text, TextColor,
    TextSize, Theme, Weight,
    interaction::{activated, reveal_focused},
    tokens::{border, space},
};
use egui::{
    Align, Frame, Id, IdSalt, Layout, Margin, Response, Stroke, Ui, UiBuilder, WidgetInfo,
    accesskit::Role, vec2,
};
use std::{borrow::Cow, hash::Hash};

use super::{action_focus, list::model::row_id};

/// Application-supplied task progress or failure.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum BackgroundTaskStatus<'a> {
    /// Progress in 0–100, or no total yet.
    Running(Option<f64>),
    /// A host-provided error message.
    Failed(Cow<'a, str>),
}

/// A display row with a stable key independent of title, status and order.
#[derive(Clone, Debug)]
pub struct BackgroundTask<'a, K> {
    key: K,
    title: Cow<'a, str>,
    status: BackgroundTaskStatus<'a>,
    action_enabled: bool,
}

impl<'a, K> BackgroundTask<'a, K> {
    /// Create a task with a unique key and current host-owned status.
    pub fn new(key: K, title: impl Into<Cow<'a, str>>, status: BackgroundTaskStatus<'a>) -> Self {
        Self {
            key,
            title: title.into(),
            status,
            action_enabled: true,
        }
    }

    /// Keep the action visible but prevent activation.
    pub fn action_enabled(mut self, enabled: bool) -> Self {
        self.action_enabled = enabled;
        self
    }
}

/// Independent host requests from the visible task rows.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BackgroundTaskRequest<K> {
    /// Cancel a running operation.
    Cancel(K),
    /// Retry a failed operation.
    Retry(K),
}

/// Accessible surface and actions requested in display order.
#[non_exhaustive]
pub struct BackgroundTasksResponse<K> {
    /// Named list surface.
    pub response: Response,
    /// Requests for the application to handle.
    pub requests: Vec<BackgroundTaskRequest<K>>,
}

/// Read-only progress and error display with keyed task actions.
#[must_use = "Call show to render and receive task requests"]
pub struct BackgroundTasks<'a, K> {
    id: IdSalt,
    tasks: &'a [BackgroundTask<'a, K>],
    name: Cow<'a, str>,
    enabled: bool,
    empty_focus: Option<Id>,
}

impl<'a, K: Clone + Hash> BackgroundTasks<'a, K> {
    /// Bind a stable ID and application-owned tasks in display order.
    pub fn new(id: impl egui::AsIdSalt, tasks: &'a [BackgroundTask<'a, K>]) -> Self {
        Self {
            id: IdSalt::new(id),
            tasks,
            name: Cow::Borrowed("Background tasks"),
            enabled: true,
            empty_focus: None,
        }
    }

    /// Name the list for assistive technology.
    pub fn accessible_name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = name.into();
        self
    }

    /// Disable every action, honoring disabled ancestors.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Focus this control when the host removes the final actionable task.
    pub fn empty_focus(mut self, target: Id) -> Self {
        self.empty_focus = Some(target);
        self
    }

    /// Render tasks and return actions without updating the jobs themselves.
    ///
    /// Keep rendering with an empty slice to allow focus to return.
    pub fn show(self, ui: &mut Ui) -> BackgroundTasksResponse<K> {
        let id = ui.make_persistent_id(("dutchy-background-tasks", self.id));
        let group = ui.scope_builder(
            UiBuilder::new()
                .scope_id(id)
                .layout(Layout::top_down(Align::Min))
                .accessibility_role(Role::List),
            |ui| self.rows(ui, id),
        );
        group.response.widget_info(|| {
            WidgetInfo::labeled(Role::List, group.response.enabled(), self.name.as_ref())
        });
        BackgroundTasksResponse {
            response: group.response,
            requests: group.inner,
        }
    }

    fn rows(&self, ui: &mut Ui, id: Id) -> Vec<BackgroundTaskRequest<K>> {
        let anchor = ui.max_rect().min;
        let interactive = self.enabled
            && ui.is_enabled()
            && !ui.is_sizing_pass()
            && ui.memory(|m| m.allows_interaction(ui.layer_id()));
        let mut actions = Vec::new();
        let mut requests = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            let row_id = row_id(id, &task.key);
            let row = ui.scope_builder(
                UiBuilder::new()
                    .scope_id(row_id)
                    .accessibility_role(Role::ListItem),
                |ui| task_row(ui, row_id, task, interactive),
            );
            row.response.ctx.accesskit_node_builder(row_id, |node| {
                node.set_position_in_set(index);
                node.set_size_of_set(self.tasks.len());
            });
            let action = row.inner;
            if action.enabled() {
                actions.push(action.id);
                reveal_focused(ui, &action, anchor);
            }
            if activated(&action) {
                action.request_focus();
                action_focus::remember(ui, id, action.id, actions.len() - 1);
                requests.push(task.request());
            }
        }
        if interactive {
            action_focus::restore(ui, id, &actions, self.empty_focus);
        } else {
            action_focus::forget(ui, id);
        }
        requests
    }
}

impl<K: Clone> BackgroundTask<'_, K> {
    fn request(&self) -> BackgroundTaskRequest<K> {
        match self.status {
            BackgroundTaskStatus::Running(_) => BackgroundTaskRequest::Cancel(self.key.clone()),
            BackgroundTaskStatus::Failed(_) => BackgroundTaskRequest::Retry(self.key.clone()),
        }
    }
}

fn task_row<K>(ui: &mut Ui, id: Id, task: &BackgroundTask<'_, K>, interactive: bool) -> Response {
    let palette = Theme::from_context(ui.ctx()).palette;
    Frame::NONE
        .stroke(Stroke::new(border::THIN, palette.border))
        .inner_margin(Margin::same(space::MD as i8))
        .show(ui, |ui| {
            let width = ui
                .available_width()
                .min(ColumnWidth::Wide.points() * 2.0)
                .max(0.0);
            let action_width = space::HERO_LARGE.min(width);
            ui.set_width(width);
            if width < ColumnWidth::Compact.points() + action_width + space::MD {
                task_content(ui, task);
                ui.add_space(space::XS);
                task_action(ui, id, task, action_width, interactive)
            } else {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = space::MD;
                    let content_width = width - action_width - space::MD;
                    ui.allocate_ui_with_layout(
                        vec2(content_width, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(content_width);
                            task_content(ui, task);
                        },
                    );
                    task_action(ui, id, task, action_width, interactive)
                })
                .inner
            }
        })
        .inner
}

fn task_content<K>(ui: &mut Ui, task: &BackgroundTask<'_, K>) {
    ui.add(Text::new(task.title.as_ref()).weight(Weight::SemiBold));
    match &task.status {
        BackgroundTaskStatus::Running(progress) => {
            ui.add(
                progress
                    .map_or_else(Progress::indeterminate, Progress::new)
                    .id_salt("progress")
                    .size(ProgressSize::Small)
                    .show_value(true)
                    .accessible_name(format!("Progress for {}", task.title)),
            );
        }
        BackgroundTaskStatus::Failed(message) => {
            ui.add(
                Text::new("Failed")
                    .size(TextSize::Sm)
                    .weight(Weight::SemiBold)
                    .color(TextColor::Destructive),
            );
            ui.add(
                Text::new(message.as_ref())
                    .size(TextSize::Sm)
                    .color(TextColor::Muted),
            );
        }
    }
}

fn task_action<K>(
    ui: &mut Ui,
    id: Id,
    task: &BackgroundTask<'_, K>,
    width: f32,
    interactive: bool,
) -> Response {
    let verb = match task.status {
        BackgroundTaskStatus::Running(_) => "Cancel",
        BackgroundTaskStatus::Failed(_) => "Retry",
    };
    let rect = egui::Rect::from_min_size(
        ui.available_rect_before_wrap().min,
        vec2(width, ControlSize::Small.height()),
    );
    let response = ui
        .scope_builder(
            UiBuilder::new()
                .scope_id(id.with("action"))
                .max_rect(rect)
                .layout(Layout::top_down(Align::Min)),
            |ui| {
                ui.add(
                    Button::new(verb)
                        .variant(ButtonVariant::Outline)
                        .size(ControlSize::Small)
                        .full_width(true)
                        .enabled(interactive && task.action_enabled),
                )
            },
        )
        .inner;
    response.widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            response.enabled(),
            format!("{verb} {}", task.title),
        )
    });
    response
}
