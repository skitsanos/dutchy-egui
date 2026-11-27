use crate::{
    ColumnWidth, ControlSize, Icon, IconButton, Text, TextColor, Theme, Weight,
    tokens::{border, space},
};
use egui::{
    Align, Frame, IdSalt, Layout, Rect, Response, Stroke, Ui, UiBuilder, WidgetInfo,
    accesskit::Role, pos2,
};
use std::{borrow::Cow, hash::Hash};

use super::list::model::row_id;

/// A label and its value. Keys must be unique within the list.
#[derive(Clone, Debug)]
pub struct DescriptionItem<'a, K> {
    key: K,
    label: Cow<'a, str>,
    value: Cow<'a, str>,
    copyable: bool,
}

impl<'a, K> DescriptionItem<'a, K> {
    /// Create a plain-text label and value with a stable key.
    pub fn new(key: K, label: impl Into<Cow<'a, str>>, value: impl Into<Cow<'a, str>>) -> Self {
        Self {
            key,
            label: label.into(),
            value: value.into(),
            copyable: false,
        }
    }

    /// Offer a button that copies the original value to the clipboard.
    pub fn copyable(mut self, copyable: bool) -> Self {
        self.copyable = copyable;
        self
    }
}

/// The list surface and the latest copy action in this frame.
#[non_exhaustive]
pub struct DescriptionListResponse<K> {
    /// The named description list.
    pub response: Response,
    /// The key whose value was sent to the clipboard, if any.
    pub copied: Option<K>,
}

/// A responsive list of application-owned labels and values.
///
/// Both columns wrap. Narrow layouts stack each label above its value.
#[must_use = "Call show to render the description list"]
pub struct DescriptionList<'a, K> {
    id: IdSalt,
    items: &'a [DescriptionItem<'a, K>],
    name: Cow<'a, str>,
    enabled: bool,
}

impl<'a, K: Clone + Hash> DescriptionList<'a, K> {
    /// Bind a stable list ID and a slice of rows.
    pub fn new(id: impl egui::AsIdSalt, items: &'a [DescriptionItem<'a, K>]) -> Self {
        Self {
            id: IdSalt::new(id),
            items,
            name: Cow::Borrowed("Description list"),
            enabled: true,
        }
    }

    /// Set the name read by assistive technology.
    pub fn accessible_name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = name.into();
        self
    }

    /// Disable copy actions. Actions also honor disabled ancestors.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Render the list at the available width and report any copy action.
    pub fn show(self, ui: &mut Ui) -> DescriptionListResponse<K> {
        let root = ui.make_persistent_id(("description-list", self.id));
        let builder = UiBuilder::new()
            .scope_id(root)
            .layout(Layout::top_down(Align::Min))
            .accessibility_role(Role::DescriptionList);
        let group = ui.scope_builder(builder, |ui| self.render(ui));
        group.response.widget_info(|| {
            WidgetInfo::labeled(
                Role::DescriptionList,
                group.response.enabled(),
                self.name.as_ref(),
            )
        });
        DescriptionListResponse {
            response: group.response,
            copied: group.inner,
        }
    }

    fn render(&self, ui: &mut Ui) -> Option<K> {
        if self.items.is_empty() {
            return None;
        }
        let width = ui.available_width();
        if width <= 2.0 * border::THIN {
            return None;
        }
        let width = if width.is_finite() {
            width
        } else {
            2.0 * ColumnWidth::Wide.points()
        };
        let rule = Stroke::new(border::THIN, Theme::from_context(ui.ctx()).palette.border);
        Frame::NONE
            .stroke(rule)
            .show(ui, |ui| {
                ui.set_width(width - 2.0 * rule.width);
                ui.spacing_mut().item_spacing.y = 0.0;
                let enabled = self.enabled && ui.memory(|m| m.allows_interaction(ui.layer_id()));
                let mut copied = None;
                for (index, item) in self.items.iter().enumerate() {
                    if index != 0 {
                        divider(ui, rule);
                    }
                    let row_id = row_id(ui.scope_id(), &item.key);
                    ui.scope_builder(UiBuilder::new().scope_id(row_id), |ui| {
                        if show_row(ui, item, enabled) {
                            copied = Some(item);
                        }
                    });
                }
                copied.map(|item| {
                    ui.ctx().copy_text(item.value.to_string());
                    item.key.clone()
                })
            })
            .inner
    }
}

fn divider(ui: &mut Ui, stroke: Stroke) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), stroke.width),
        egui::Sense::hover(),
    );
    ui.painter().hline(rect.x_range(), rect.center().y, stroke);
}

fn show_row<K>(ui: &mut Ui, item: &DescriptionItem<'_, K>, enabled: bool) -> bool {
    let row = ui.available_rect_before_wrap();
    let padding = space::MD.min(row.width() / 4.0);
    let left = row.left() + padding;
    let top = row.top() + space::SM;
    let right = row.right() - padding;
    let content_width = right - left;
    let label_width = ColumnWidth::Compact.points();
    let stacked = content_width < 2.0 * label_width + space::LG;
    let label_right = if stacked { right } else { left + label_width };
    let term = text_slot(
        ui,
        pos2(left, top),
        label_right,
        Text::new(item.label.as_ref())
            .weight(Weight::SemiBold)
            .color(TextColor::Muted),
        Role::Term,
        &item.label,
    );

    let value_pos = if stacked {
        pos2(left, term.bottom() + space::XS)
    } else {
        pos2(label_right + space::LG, top)
    };
    let copy_size = ControlSize::Small.height();
    let copy_left = (right - copy_size).max(row.left());
    let beside_value = item.copyable && right - value_pos.x >= copy_size + space::SM + space::MAJOR;
    let value_right = if beside_value {
        copy_left - space::SM
    } else {
        right
    };
    let value = text_slot(
        ui,
        value_pos,
        value_right,
        Text::new(item.value.as_ref()),
        Role::Definition,
        &item.value,
    );
    let mut bottom = term.bottom().max(value.bottom());
    let mut copied = false;
    if item.copyable {
        let copy_top = if beside_value {
            value_pos.y
        } else {
            bottom + space::XS
        };
        let response = copy_button(ui, item, pos2(copy_left, copy_top), row, enabled);
        bottom = bottom.max(response.rect.bottom());
        copied = !ui.is_sizing_pass() && response.enabled() && response.clicked();
    }
    ui.advance_cursor_after_rect(Rect::from_min_max(
        row.min,
        pos2(row.right(), bottom + space::SM),
    ));
    copied
}

fn text_slot(
    ui: &mut Ui,
    start: egui::Pos2,
    right: f32,
    text: Text<'_>,
    role: Role,
    name: &str,
) -> Rect {
    let mut slot = ui.new_child(UiBuilder::new().id_salt(role).max_rect(Rect::from_min_max(
        start,
        pos2(right, ui.max_rect().bottom().max(start.y)),
    )));
    let clip = ui.clip_rect();
    slot.set_clip_rect(clip.intersect(Rect::from_x_y_ranges(start.x..=right, clip.y_range())));
    let response = slot.add(text);
    response.ctx.accesskit_node_builder(response.id, |node| {
        node.set_role(role);
        node.set_label(name.to_string());
        node.set_value(name.to_string());
    });
    response.rect
}

fn copy_button<K>(
    ui: &mut Ui,
    item: &DescriptionItem<'_, K>,
    start: egui::Pos2,
    row: Rect,
    enabled: bool,
) -> Response {
    let size = ControlSize::Small;
    let width = size.height().min(row.right() - start.x);
    let bounds = Rect::from_min_size(start, egui::vec2(width, size.height()));
    let mut slot = ui.new_child(UiBuilder::new().id_salt("copy-slot").max_rect(bounds));
    let clip = ui.clip_rect();
    slot.set_clip_rect(clip.intersect(Rect::from_x_y_ranges(row.x_range(), clip.y_range())));
    let response = slot.add(
        IconButton::new("copy", format!("Copy {}", item.label), Icon::Copy)
            .size(size)
            .enabled(enabled),
    );
    if response.gained_focus() {
        response.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
    }
    response
}
