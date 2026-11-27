use crate::{
    ColumnWidth, ControlSize, Icon, Text, TextColor, TextSize, Theme, Weight,
    interaction::paint_focus_inside,
    tokens::{border, control, list, space},
};
use egui::{
    Id, IdSalt, Rect, Response, Sense, Stroke, Ui, UiBuilder, WidgetInfo,
    accesskit::{AriaCurrent, Role},
    pos2, vec2,
};
use std::borrow::Cow;

use super::{
    list::model::row_id,
    navigation::{self, Axis},
};

/// One application destination. Keys must be unique within the sidebar.
#[derive(Clone, Debug)]
pub struct SidebarItem<'a, K> {
    key: K,
    label: Cow<'a, str>,
    icon: Icon,
    count: Option<usize>,
    separator: bool,
    enabled: bool,
}

impl<'a, K> SidebarItem<'a, K> {
    /// Define a destination and its icon. The label also names the compact row.
    pub fn new(key: K, label: impl Into<Cow<'a, str>>, icon: Icon) -> Self {
        Self {
            key,
            label: label.into(),
            icon,
            count: None,
            separator: false,
            enabled: true,
        }
    }

    /// Show a count and expose its full value as the row's description.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// Draw a divider above the destination.
    pub fn separator_before(mut self, separator: bool) -> Self {
        self.separator = separator;
        self
    }

    /// Keep the destination visible while skipping it during navigation.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Navigation surface and the destination requested in this frame.
#[non_exhaustive]
pub struct SidebarResponse<K> {
    /// Named navigation surface.
    pub response: Response,
    /// Destination activated by pointer, keyboard or assistive technology.
    pub requested: Option<K>,
}

/// Sidebar navigation with a compact icon mode and host-owned routing.
#[must_use = "Call show to render the sidebar"]
pub struct Sidebar<'a, K> {
    id: IdSalt,
    items: &'a [SidebarItem<'a, K>],
    active: Option<&'a K>,
    name: Cow<'a, str>,
    compact: bool,
    enabled: bool,
    height: f32,
}

impl<'a, K: Clone + Eq + std::hash::Hash> Sidebar<'a, K> {
    /// Bind a stable ID and a slice of destinations.
    pub fn new(id: impl egui::AsIdSalt, items: &'a [SidebarItem<'a, K>]) -> Self {
        Self {
            id: IdSalt::new(id),
            items,
            active: None,
            name: Cow::Borrowed("Sidebar"),
            compact: false,
            enabled: true,
            height: list::HEIGHT,
        }
    }

    /// Mark the host's current destination.
    pub fn active(mut self, key: &'a K) -> Self {
        self.active = Some(key);
        self
    }

    /// Name the navigation landmark.
    pub fn accessible_name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = name.into();
        self
    }

    /// Use the icon rail. Counts and accessible names are retained.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Limit the scroll viewport height.
    pub fn max_height(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.height = height.clamp(control::INDICATOR, list::MAX_HEIGHT);
        }
        self
    }

    /// Disable interaction and honor any disabled ancestor.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Render within the host's layout and return a navigation request.
    pub fn show(self, ui: &mut Ui) -> SidebarResponse<K> {
        let root = ui.make_persistent_id(("sidebar", self.id));
        let builder = UiBuilder::new()
            .scope_id(root)
            .accessibility_role(Role::Navigation);
        let interactive = self.enabled && ui.memory(|m| m.allows_interaction(ui.layer_id()));
        let builder = if interactive {
            builder
        } else {
            builder.disabled()
        };
        let group = ui.scope_builder(builder, |ui| self.render(ui, root));
        let response = group.response;
        response.widget_info(|| {
            WidgetInfo::labeled(Role::Navigation, response.enabled(), self.name.as_ref())
        });
        SidebarResponse {
            response,
            requested: group.inner,
        }
    }

    fn render(&self, ui: &mut Ui, root: Id) -> Option<K> {
        let width = if self.compact {
            space::MAJOR
        } else {
            ColumnWidth::Standard.points()
        };
        ui.set_width(width.min(ui.available_width()).max(0.0));
        let ids: Vec<_> = self
            .items
            .iter()
            .filter(|item| item.enabled)
            .map(|item| row_id(root, &item.key))
            .collect();
        let active_id = self
            .active
            .map(|key| row_id(root, key))
            .filter(|id| ids.contains(id));
        let mut focus = Focus::load(ui, root);
        focus.prepare(ui, &ids, active_id);
        let theme = Theme::from_context(ui.ctx());
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt("destinations")
            .max_height(self.height)
            .auto_shrink([false, true]);
        if !ui.is_enabled() {
            scroll = scroll.scroll_source(egui::scroll_area::ScrollSource::NONE);
        }
        let requested = scroll
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let mut request = None;
                for item in self.items {
                    let id = row_id(root, &item.key);
                    let current = self.active == Some(&item.key);
                    if self.row(ui, theme, item, id, current, focus.tab == Some(id)) {
                        request = Some(item.key.clone());
                        focus.tab = Some(id);
                    }
                }
                request
            })
            .inner;
        focus.ids = ids;
        ui.ctx().data_mut(|data| data.insert_temp(root, focus));
        requested
    }

    fn row(
        &self,
        ui: &mut Ui,
        theme: Theme,
        item: &SidebarItem<'_, K>,
        id: Id,
        current: bool,
        tab: bool,
    ) -> bool {
        let (rect, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), ControlSize::Medium.height()),
            Sense::hover(),
        );
        let mut child = ui.new_child(UiBuilder::new().id_salt(id).max_rect(rect));
        if !item.enabled {
            child.disable();
        }
        let sense = if tab { Sense::click() } else { Sense::CLICK };
        let response = child.interact(rect, id, sense);
        let clicked = response.enabled() && response.clicked();
        if clicked {
            response.request_focus();
        }
        row_metadata(&child, &response, item, current);
        paint_row(&child, theme, item, &response, current, self.compact);
        if self.compact {
            response.on_hover_text(item.label.as_ref());
        }
        clicked
    }
}

#[derive(Clone, Default)]
struct Focus {
    tab: Option<Id>,
    ids: Vec<Id>,
}

impl Focus {
    fn load(ui: &Ui, root: Id) -> Self {
        ui.ctx()
            .data(|data| data.get_temp(root).unwrap_or_default())
    }

    fn prepare(&mut self, ui: &Ui, ids: &[Id], active: Option<Id>) {
        if !ui.is_enabled() {
            return;
        }
        let focused = ui.memory(|m| m.focused());
        self.tab = self
            .tab
            .filter(|id| ids.contains(id))
            .or(active)
            .or_else(|| ids.first().copied());
        if let Some(old) = focused.filter(|id| self.ids.contains(id) && !ids.contains(id)) {
            ui.memory_mut(|m| {
                if let Some(tab) = self.tab {
                    m.request_focus(tab);
                } else {
                    m.surrender_focus(old);
                }
            });
        }
        navigation::navigate(ui, ids, Axis::Vertical);
        if let Some(current) = ui.memory(|m| m.focused()).filter(|id| ids.contains(id)) {
            self.tab = Some(current);
        }
    }
}

fn row_metadata<K>(ui: &Ui, response: &Response, item: &SidebarItem<'_, K>, current: bool) {
    response
        .widget_info(|| WidgetInfo::labeled(Role::Button, response.enabled(), item.label.as_ref()));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        if current {
            node.set_aria_current(AriaCurrent::Page);
        }
        if let Some(count) = item.count {
            node.set_description(count.to_string());
        }
    });
    if response.has_focus() {
        navigation::lock_arrows(ui, response.id, Axis::Vertical);
        if response.gained_focus() {
            response.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
        }
    }
}

fn paint_row<K>(
    ui: &Ui,
    theme: Theme,
    item: &SidebarItem<'_, K>,
    response: &Response,
    current: bool,
    compact: bool,
) {
    let rect = response.rect;
    let p = theme.palette;
    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(rect));
    let (ink, fill) = if current {
        (p.background, p.foreground)
    } else if response.hovered() {
        (p.foreground, p.muted)
    } else {
        (p.foreground, p.background)
    };
    painter.rect_filled(rect, 0, fill);
    if item.separator {
        painter.hline(
            rect.x_range(),
            rect.top() + border::THIN / 2.0,
            Stroke::new(border::THIN, p.border),
        );
    }
    let icon_center = if compact && item.count.is_some() {
        rect.left() + space::XL
    } else if compact {
        rect.center().x
    } else {
        rect.left() + space::XXL
    };
    let icon_size = control::INDICATOR.min(rect.width());
    item.icon.paint(
        &painter,
        Rect::from_center_size(
            pos2(icon_center, rect.center().y),
            vec2(icon_size, icon_size),
        ),
        ink,
    );
    let label_right = item.count.map_or(rect.right() - space::MD, |count| {
        paint_count(ui, theme, rect, count, compact)
    });
    if !compact {
        let x = rect.left() + space::LARGE;
        let width = (label_right - x).max(0.0);
        let mut job = Text::new(item.label.replace(['\n', '\r'], " "))
            .weight(Weight::SemiBold)
            .size(TextSize::Sm)
            .color(TextColor::Custom(ink))
            .layout_job(&theme, f32::INFINITY);
        job.wrap = egui::text::TextWrapping::truncate_at_width(width);
        let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
        painter.galley(
            pos2(x, rect.center().y - galley.size().y / 2.0),
            galley,
            ink,
        );
    }
    paint_focus_inside(ui, response, if current { p.background } else { p.primary });
}

fn paint_count(ui: &Ui, theme: Theme, row: Rect, count: usize, compact: bool) -> f32 {
    let label = if count > 99 {
        "99+".to_owned()
    } else {
        count.to_string()
    };
    let p = theme.palette;
    let job = Text::new(label)
        .size(TextSize::Xs)
        .color(TextColor::Custom(p.foreground))
        .layout_job(&theme, f32::INFINITY);
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let inset = if compact { space::XS } else { space::MD };
    let height = galley.size().y + space::XS;
    let right = row.right() - inset;
    let padding = if compact { space::XS } else { space::SM };
    let left = right - galley.size().x - padding;
    let top = if compact {
        row.top() + space::XS
    } else {
        row.center().y - height / 2.0
    };
    let rect = Rect::from_min_max(pos2(left, top), pos2(right, top + height));
    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(row));
    painter.rect_filled(rect, 0, p.muted);
    painter.galley(rect.center() - galley.size() / 2.0, galley, p.foreground);
    left - space::SM
}
