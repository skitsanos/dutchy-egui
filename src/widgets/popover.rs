mod layers;

use crate::{
    ColumnWidth, Theme,
    interaction::activated,
    tokens::{border, menu, space},
};
use egui::{
    Align, Frame, IdSalt, InnerResponse, Key, LayerId, Layout, Margin, Modifiers, Popup,
    PopupCloseBehavior, Rect, RectAlign, Response, ScrollArea, Stroke, Ui, UiBuilder,
    accesskit::HasPopup,
};
use std::borrow::Cow;

/// Why the widget closed a popover in this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PopoverDismissal {
    /// The trigger was activated again.
    Trigger,
    /// Escape closed the surface.
    Escape,
    /// The pointer clicked outside the surface and its trigger.
    Outside,
    /// The content called `Ui::close`.
    Content,
    /// The trigger became disabled, covered by a modal, or clipped out of view.
    AnchorUnavailable,
}

/// The trigger, rendered content, and any dismissal applied to the host flag.
#[non_exhaustive]
pub struct PopoverResponse<R> {
    /// Original trigger, retaining its name and interaction.
    pub trigger: Response,
    /// Surface response and the content's value if it ran this frame.
    pub popup: Option<InnerResponse<R>>,
    /// The dismissal source. External changes to the flag have no source.
    pub dismissed: Option<PopoverDismissal>,
}

/// A named, non-modal surface for ordinary egui content.
#[must_use = "Call show to render the popover"]
pub struct Popover<'a> {
    id: IdSalt,
    open: &'a mut bool,
    name: Cow<'a, str>,
    width: f32,
    enabled: bool,
}

#[derive(Clone, Default)]
struct Memory {
    last_frame: Option<u64>,
    was_open: bool,
    opened_frame: u64,
    toggled_frame: Option<u64>,
    restore_pending: bool,
    /// Child popups that were given Escape in the previous pass.
    given_escape: Vec<LayerId>,
}

impl<'a> Popover<'a> {
    /// Bind a stable ID, host-owned open flag, and accessible surface name.
    pub fn new(id: impl egui::AsIdSalt, open: &'a mut bool, name: impl Into<Cow<'a, str>>) -> Self {
        Self {
            id: IdSalt::new(id),
            open,
            name: name.into(),
            width: ColumnWidth::Wide.points(),
            enabled: true,
        }
    }

    /// Preferred outer width in points, capped by the viewport.
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.width = width;
        }
        self
    }

    /// Disable the trigger and close the surface. Ancestor state also applies.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Render the trigger at the current cursor. Popup content takes no host layout space.
    pub fn show<R>(
        mut self,
        ui: &mut Ui,
        trigger: impl FnOnce(&mut Ui) -> Response,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> PopoverResponse<R> {
        let root = ui.make_persistent_id(("dutchy-popover", self.id));
        let mut memory = ui
            .ctx()
            .data(|d| d.get_temp::<Memory>(root).unwrap_or_default());
        let mut trigger = ui
            .scope_builder(UiBuilder::new().scope_id(root), |ui| {
                ui.add_enabled_ui(self.enabled, trigger).inner
            })
            .inner;
        if ui.is_sizing_pass() {
            return PopoverResponse {
                trigger,
                popup: None,
                dismissed: None,
            };
        }
        let was_open = *self.open;
        let frame = ui.ctx().cumulative_frame_nr();
        let usable = trigger.enabled()
            && trigger.interact_rect.is_positive()
            && ui.memory(|m| m.allows_interaction(trigger.layer_id));
        let mut dismissed = self.toggle(&trigger, &mut memory, frame, usable);
        let id = root.with("surface");
        let given_escape = std::mem::take(&mut memory.given_escape);
        let mut children = layers::Children::default();
        let popup = (*self.open)
            .then(|| {
                self.surface(&trigger, id, |ui| {
                    layers::show_content(ui, &mut children, &given_escape, content)
                })
            })
            .flatten();
        if let Some(shown) = &popup {
            set_bounds(id, &shown.response);
            let settled = memory.opened_frame != frame;
            dismissed = dismissal(&trigger, &shown.response, settled, &children);
            *self.open = dismissed.is_none();
            if children.escape == layers::Escape::GivenToChildren && *self.open {
                memory.given_escape = children.layers;
                ui.ctx().request_repaint();
            }
        }
        memory.restore_pending |= !*self.open && (memory.was_open || dismissed.is_some());
        memory.was_open = *self.open;
        if memory.restore_pending {
            memory.restore_pending = !restore_focus(&trigger, id, usable);
        }
        if *self.open {
            crate::commands::dispatch::mark_overlay(ui.ctx());
        }
        if was_open != *self.open {
            trigger.mark_changed();
            ui.ctx().request_repaint();
        }
        trigger.ctx.accesskit_node_builder(trigger.id, |node| {
            node.set_has_popup(HasPopup::Dialog);
            node.set_expanded(*self.open);
            // Popup establishes the accessibility parent. Expose its ID as the controlled surface.
            if *self.open && popup.is_some() {
                node.push_controlled(id.accesskit_id());
            }
        });
        ui.ctx().data_mut(|d| d.insert_temp(root, memory));
        PopoverResponse {
            trigger,
            popup,
            dismissed,
        }
    }

    fn toggle(
        &mut self,
        trigger: &Response,
        memory: &mut Memory,
        frame: u64,
        usable: bool,
    ) -> Option<PopoverDismissal> {
        let skipped = memory.was_open && memory.last_frame.is_some_and(|last| frame > last + 1);
        memory.last_frame = Some(frame);
        if *self.open && (!usable || skipped) {
            *self.open = false;
            return Some(PopoverDismissal::AnchorUnavailable);
        }
        if usable && memory.toggled_frame != Some(frame) && activated(trigger) {
            memory.toggled_frame = Some(frame);
            *self.open = !*self.open;
            if !*self.open {
                return Some(PopoverDismissal::Trigger);
            }
            if trigger.sense.is_focusable() {
                trigger.request_focus();
            }
        }
        if *self.open && !memory.was_open {
            memory.opened_frame = frame;
            memory.restore_pending = false;
        }
        None
    }

    fn surface<R>(
        &self,
        trigger: &Response,
        id: egui::Id,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Option<InnerResponse<R>> {
        let ctx = &trigger.ctx;
        let viewport = ctx.content_rect();
        let anchor = screen_rect(trigger, trigger.rect);
        let inset = space::MD + border::STANDARD;
        let width = self.width.min(viewport.width()).max(0.0);
        let below = viewport.bottom() - anchor.bottom();
        let above = anchor.top() - viewport.top();
        let body_height = (below.max(above) - menu::POPUP_GAP - inset * 2.0)
            .clamp(0.0, menu::DROPDOWN_MAX_HEIGHT);
        let body_width = (width - inset * 2.0).max(0.0);
        let palette = Theme::from_context(ctx).palette;
        let layer = egui::LayerId::new(egui::Order::Foreground, id);
        if trigger.layer_id.order == layer.order {
            ctx.set_sublayer(trigger.layer_id, layer);
        }
        let popup = Popup::from_response(trigger)
            .id(id)
            .close_behavior(PopupCloseBehavior::IgnoreClicks)
            .gap(menu::POPUP_GAP)
            .width(width)
            .accessible_name(self.name.to_string())
            .layout(Layout::top_down(Align::Min))
            .frame(
                Frame::NONE
                    .fill(palette.background)
                    .stroke(Stroke::new(border::STANDARD, palette.border))
                    .inner_margin(Margin::same(space::MD as i8)),
            );
        let expected_height = popup
            .get_expected_size()
            .map_or(body_height + inset * 2.0, |size| size.y);
        let alignments = if below < expected_height + menu::POPUP_GAP && above > below {
            [RectAlign::TOP_START, RectAlign::TOP_END]
        } else {
            [RectAlign::BOTTOM_START, RectAlign::BOTTOM_END]
        };
        popup
            .align(alignments[0])
            .align_alternatives(&alignments[1..])
            .show(|ui| {
                ui.set_width(body_width);
                ScrollArea::both()
                    .auto_shrink([false, true])
                    .max_width(body_width)
                    .max_height(body_height)
                    .show(ui, content)
                    .inner
            })
    }
}

fn set_bounds(id: egui::Id, response: &Response) {
    let rect = response.rect;
    response.ctx.accesskit_node_builder(id, |node| {
        node.set_bounds(egui::accesskit::Rect {
            x0: rect.left().into(),
            y0: rect.top().into(),
            x1: rect.right().into(),
            y1: rect.bottom().into(),
        });
    });
}

fn screen_rect(response: &Response, rect: Rect) -> Rect {
    response
        .ctx
        .layer_transform_to_global(response.layer_id)
        .map_or(rect, |transform| transform * rect)
}

fn dismissal(
    trigger: &Response,
    popup: &Response,
    settled: bool,
    children: &layers::Children,
) -> Option<PopoverDismissal> {
    let ctx = &trigger.ctx;
    let unanswered = children.escape == layers::Escape::Unanswered;
    if unanswered && ctx.input(|i| i.key_pressed(Key::Escape)) {
        // The previous press closes Popover. Leave the new press for its parent.
        return Some(PopoverDismissal::Escape);
    }
    if popup.should_close() {
        return Some(
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                PopoverDismissal::Escape
            } else {
                PopoverDismissal::Content
            },
        );
    }
    let outside = settled
        && ctx.input(|i| i.pointer.any_click())
        && ctx.pointer_interact_pos().is_some_and(|pos| {
            !ctx.rect_contains_pointer(trigger.layer_id, trigger.interact_rect)
                && !ctx.rect_contains_pointer(popup.layer_id, popup.rect)
                && !ctx
                    .layer_id_at(pos)
                    .is_some_and(|layer| children.layers.contains(&layer))
        });
    outside
        .then_some(PopoverDismissal::Outside)
        .or(unanswered.then_some(PopoverDismissal::Escape))
}

fn restore_focus(trigger: &Response, surface: egui::Id, usable: bool) -> bool {
    if !usable || !trigger.sense.is_focusable() {
        return true;
    }
    let ctx = &trigger.ctx;
    let focused = ctx.memory(|m| m.focused());
    let moved = focused
        .and_then(|id| ctx.read_response(id))
        .is_some_and(|r| r.id != trigger.id && r.layer_id.id != surface);
    if moved || trigger.has_focus() {
        return true;
    }
    if ctx.input(|i| i.key_down(Key::Enter) || i.key_down(Key::Space)) {
        return false;
    }
    if ctx.input(|i| i.key_pressed(Key::Enter) || i.key_pressed(Key::Space)) {
        ctx.request_repaint();
        return false;
    }
    trigger.request_focus();
    true
}
