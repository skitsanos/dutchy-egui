use crate::{
    Theme,
    interaction::paint_focus_inside,
    tokens::{border, control, space, split_pane},
};
use egui::{
    Key, Modifiers, PointerButton, Response, Sense, Stroke, StrokeKind, Ui, WidgetInfo,
    accesskit::{Action, ActionData, Role},
    vec2,
};
use std::ops::RangeInclusive;

pub(super) struct Resize<'a> {
    pub height: &'a mut f32,
    pub limits: RangeInclusive<f32>,
}

#[derive(Clone, Copy)]
struct Grab {
    origin: f32,
    height: f32,
}

impl Resize<'_> {
    pub fn normalize(&mut self) {
        let min = finite(*self.limits.start(), control::TEXTAREA_MIN_HEIGHT)
            .clamp(space::MAJOR, split_pane::MAX_SIZE);
        let max = finite(*self.limits.end(), split_pane::HEIGHT).clamp(min, split_pane::MAX_SIZE);
        self.limits = min..=max;
        *self.height = finite(*self.height, min).clamp(min, max);
    }

    pub fn grip(&mut self, ui: &mut Ui, editor: &Response, name: &str) {
        let width = ui.available_width().min(control::TEXTAREA_RESIZE_GRIP);
        let (rect, _) =
            ui.allocate_exact_size(vec2(width, control::TEXTAREA_RESIZE_GRIP), Sense::hover());
        let id = editor.id.with("resize");
        let editable = editor.enabled()
            && !ui.is_sizing_pass()
            && self.limits.start() < self.limits.end()
            && ui.memory(|m| m.allows_interaction(ui.layer_id()));
        let mut child = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(rect));
        if !editable {
            child.disable();
        }
        let grip = child.interact(rect, id, Sense::drag());
        let previous = *self.height;
        if editable {
            self.handle_input(ui, &grip);
        } else {
            ui.ctx().data_mut(|data| data.remove::<Grab>(id));
        }
        metadata(&grip, editor, name, self, editable);
        paint(&child, &grip);
        if previous != *self.height {
            ui.ctx().request_repaint();
        }
    }

    fn handle_input(&mut self, ui: &Ui, grip: &Response) {
        if grip.has_focus() {
            super::super::navigation::lock_arrows(
                ui,
                grip.id,
                super::super::navigation::Axis::Vertical,
            );
            if let Some(height) = key_height(ui, *self.height, &self.limits) {
                *self.height = height;
            }
        }
        *self.height = assistive_height(ui, grip, *self.height, &self.limits);
        *self.height = self.drag_height(ui, grip);
    }

    fn drag_height(&self, ui: &Ui, grip: &Response) -> f32 {
        let pointer = grip.interact_pointer_pos();
        let button = PointerButton::Primary;
        if grip.drag_started_by(button)
            && let Some(pos) = pointer
        {
            let origin = pos.y - grip.total_drag_delta().unwrap_or_default().y;
            let grab = Grab {
                origin,
                height: *self.height,
            };
            ui.ctx().data_mut(|data| data.insert_temp(grip.id, grab));
            grip.request_focus();
        }
        let grab = ui.ctx().data_mut(|data| {
            let grab = data.get_temp::<Grab>(grip.id);
            if !grip.dragged() {
                data.remove::<Grab>(grip.id);
            }
            grab
        });
        if (grip.dragged_by(button) || grip.drag_stopped_by(button))
            && let (Some(grab), Some(pos)) = (grab, pointer)
        {
            return (grab.height + pos.y - grab.origin)
                .clamp(*self.limits.start(), *self.limits.end());
        }
        *self.height
    }
}

fn finite(value: f32, default: f32) -> f32 {
    if value.is_finite() { value } else { default }
}

fn key_height(ui: &Ui, value: f32, limits: &RangeInclusive<f32>) -> Option<f32> {
    let next = ui.input_mut(|input| {
        if input.consume_key(Modifiers::NONE, Key::ArrowDown) {
            Some(value + split_pane::STEP)
        } else if input.consume_key(Modifiers::NONE, Key::ArrowUp) {
            Some(value - split_pane::STEP)
        } else if input.consume_key(Modifiers::NONE, Key::Home) {
            Some(*limits.start())
        } else if input.consume_key(Modifiers::NONE, Key::End) {
            Some(*limits.end())
        } else {
            None
        }
    })?;
    Some(next.clamp(*limits.start(), *limits.end()))
}

fn assistive_height(ui: &Ui, grip: &Response, mut value: f32, limits: &RangeInclusive<f32>) -> f32 {
    ui.input_mut(|input| {
        input.consume_accesskit_action_requests(grip.id, |request| {
            let next = match request.action {
                Action::Increment => Some(f64::from(value + split_pane::STEP)),
                Action::Decrement => Some(f64::from(value - split_pane::STEP)),
                Action::SetValue => match &request.data {
                    Some(ActionData::NumericValue(value)) => Some(*value),
                    Some(ActionData::Value(value)) => value.parse().ok(),
                    _ => None,
                },
                _ => return false,
            };
            if let Some(next) = next.filter(|next| next.is_finite()) {
                value = next.clamp(f64::from(*limits.start()), f64::from(*limits.end())) as f32;
            }
            true
        });
    });
    value
}

fn metadata(grip: &Response, editor: &Response, name: &str, resize: &Resize<'_>, editable: bool) {
    grip.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::Splitter, editable, name);
        info.value = Some(f64::from(*resize.height));
        info
    });
    grip.ctx.accesskit_node_builder(grip.id, |node| {
        node.set_orientation(egui::accesskit::Orientation::Horizontal);
        node.set_controls(vec![editor.id.accesskit_id()]);
        node.set_min_numeric_value(f64::from(*resize.limits.start()));
        node.set_max_numeric_value(f64::from(*resize.limits.end()));
        node.set_numeric_value_step(f64::from(split_pane::STEP));
        if editable {
            node.add_action(Action::SetValue);
            if *resize.height < *resize.limits.end() {
                node.add_action(Action::Increment);
            }
            if *resize.height > *resize.limits.start() {
                node.add_action(Action::Decrement);
            }
        }
    });
}

fn paint(ui: &Ui, grip: &Response) {
    let p = Theme::from_context(ui.ctx()).palette;
    let hot = grip.hovered() || grip.dragged();
    let ink = if hot { p.primary } else { p.muted_foreground };
    let rect = grip.rect;
    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(rect));
    painter.rect(
        rect,
        0,
        if hot { p.muted } else { p.background },
        Stroke::new(border::THIN, p.border),
        StrokeKind::Inside,
    );
    let end = rect.right_bottom() - vec2(space::XS, space::XS);
    for length in [space::XS, space::SM, space::MD] {
        painter.line_segment(
            [end - vec2(length, 0.0), end - vec2(0.0, length)],
            Stroke::new(border::THIN, ink),
        );
    }
    if hot {
        grip.clone()
            .on_hover_and_drag_cursor(egui::CursorIcon::ResizeVertical);
    }
    paint_focus_inside(ui, grip, p.primary);
}
