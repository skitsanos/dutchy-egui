use crate::{
    ColumnWidth, StatusTone, Text, TextColor, TextSize, Theme, Weight,
    tokens::{Palette, border, space},
};
use egui::{
    Align, Frame, IdSalt, Layout, Margin, Rect, Response, Stroke, Ui, UiBuilder, WidgetInfo,
    accesskit::Role, vec2,
};
use std::{borrow::Cow, hash::Hash};

use super::list::model::row_id;

/// One activity entry. Keys must be unique within the feed.
#[derive(Clone, Debug)]
pub struct ActivityItem<'a, K> {
    key: K,
    title: Cow<'a, str>,
    time: Cow<'a, str>,
    description: Option<Cow<'a, str>>,
    tone: StatusTone,
}

impl<'a, K> ActivityItem<'a, K> {
    /// Set a stable key, title, and host-formatted time. An empty time is omitted.
    pub fn new(key: K, title: impl Into<Cow<'a, str>>, time: impl Into<Cow<'a, str>>) -> Self {
        Self {
            key,
            title: title.into(),
            time: time.into(),
            description: None,
            tone: StatusTone::Default,
        }
    }

    /// Add supporting text below the time.
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Color the square marker. Include any status information in the text.
    pub fn tone(mut self, tone: StatusTone) -> Self {
        self.tone = tone;
        self
    }
}

/// A read-only feed of keyed events in host-supplied order.
#[must_use = "Call show to render the activity feed"]
pub struct Activity<'a, K> {
    id: IdSalt,
    items: &'a [ActivityItem<'a, K>],
    name: Cow<'a, str>,
    timeline: bool,
}

impl<'a, K: Hash> Activity<'a, K> {
    /// Bind a stable feed ID and a slice of entries.
    pub fn new(id: impl egui::AsIdSalt, items: &'a [ActivityItem<'a, K>]) -> Self {
        Self {
            id: IdSalt::new(id),
            items,
            name: Cow::Borrowed("Activity"),
            timeline: false,
        }
    }

    /// Name the feed for assistive technology.
    pub fn accessible_name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = name.into();
        self
    }

    /// Connect consecutive markers with a vertical rule.
    pub fn timeline(mut self, timeline: bool) -> Self {
        self.timeline = timeline;
        self
    }

    /// Render the entries as a named list at the available width.
    pub fn show(self, ui: &mut Ui) -> Response {
        let id = ui.make_persistent_id(("activity", self.id));
        let response = ui
            .scope_builder(
                UiBuilder::new()
                    .scope_id(id)
                    .layout(Layout::top_down(Align::Min))
                    .accessibility_role(Role::List),
                |ui| self.feed(ui),
            )
            .response;
        response.widget_info(|| {
            WidgetInfo::labeled(Role::List, response.enabled(), self.name.as_ref())
        });
        response
    }

    fn feed(&self, ui: &mut Ui) {
        let available = ui.available_width();
        let margin = space::LG + border::THIN;
        if self.items.is_empty() || available <= 2.0 * margin {
            return;
        }
        let width = if available.is_finite() {
            available
        } else {
            ColumnWidth::Wide.points()
        };
        let palette = Theme::from_context(ui.ctx()).palette;
        let frame = Frame::NONE
            .fill(palette.background)
            .stroke(Stroke::new(border::THIN, palette.border))
            .inner_margin(Margin::same(space::LG as i8))
            .show(ui, |ui| {
                ui.visuals_mut().override_text_color = None;
                ui.set_width(width - 2.0 * margin);
                ui.spacing_mut().item_spacing.y = 0.0;
                self.entries(ui, &palette);
            });
        let edge = Rect::from_min_size(
            frame.response.rect.min,
            vec2(border::ACCENT, frame.response.rect.height()),
        );
        ui.painter().rect_filled(edge, 0, palette.foreground);
    }

    fn entries(&self, ui: &mut Ui, palette: &Palette) {
        let mut previous: Option<Rect> = None;
        for (index, item) in self.items.iter().enumerate() {
            let id = row_id(ui.scope_id(), &item.key);
            let row = ui.scope_builder(
                UiBuilder::new()
                    .scope_id(id)
                    .accessibility_role(Role::ListItem),
                |ui| entry(ui, item),
            );
            row.response.ctx.accesskit_node_builder(id, |node| {
                node.set_position_in_set(index);
                node.set_size_of_set(self.items.len());
            });
            let marker = row.inner;
            if self.timeline
                && let Some(previous) = previous
            {
                ui.painter().vline(
                    marker.center().x,
                    previous.bottom()..=marker.top(),
                    Stroke::new(border::THIN, palette.border),
                );
            }
            ui.painter()
                .rect_filled(marker, 0, item.tone.color(palette));
            previous = Some(marker);
            if index + 1 < self.items.len() {
                ui.add_space(space::LG);
            }
        }
    }
}

fn entry<K>(ui: &mut Ui, item: &ActivityItem<'_, K>) -> Rect {
    ui.horizontal_top(|ui| {
        let available = ui.available_width().max(0.0);
        ui.spacing_mut().item_spacing.x = space::MD.min(available / 4.0);
        let title_line = TextSize::Sm.points() * TextSize::Sm.line_height();
        let marker_size = space::SM.min(available / 4.0);
        let (_, gutter) = ui.allocate_space(vec2(marker_size, title_line));
        ui.vertical(|ui| {
            let clip = ui.clip_rect();
            let text = ui.available_rect_before_wrap();
            ui.set_clip_rect(clip.intersect(Rect::from_x_y_ranges(text.x_range(), clip.y_range())));
            ui.spacing_mut().item_spacing.y = space::XS;
            ui.add(
                Text::new(item.title.as_ref())
                    .size(TextSize::Sm)
                    .weight(Weight::SemiBold),
            );
            if !item.time.is_empty() {
                ui.add(
                    Text::new(item.time.as_ref())
                        .size(TextSize::Xs)
                        .color(TextColor::Muted),
                );
            }
            if let Some(description) = &item.description {
                ui.add(
                    Text::new(description.as_ref())
                        .size(TextSize::Sm)
                        .color(TextColor::Muted),
                );
            }
        });
        Rect::from_center_size(gutter.center(), vec2(marker_size, marker_size))
    })
    .inner
}
