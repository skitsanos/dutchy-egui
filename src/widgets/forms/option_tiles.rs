use super::{SelectOption, style};
use crate::{
    Icon, Text, TextColor, TextSize, Theme, Weight,
    interaction::paint_focus_inside,
    tokens::{border, control, space},
    widgets::navigation::{self, Axis},
};
use egui::{
    IdSalt, Rect, Response, Sense, Stroke, StrokeKind, Ui, UiBuilder, Widget, WidgetInfo,
    accesskit::Role, pos2, vec2,
};
use std::borrow::Cow;

#[derive(Clone, Copy, Debug)]
enum Preview {
    Icon(Icon),
    Ratio(u16, u16),
    Swatch(egui::Color32),
}

/// A keyed choice with an optional visual preview.
#[derive(Clone, Debug)]
pub struct OptionTile<'a, T> {
    option: SelectOption<'a, T>,
    preview: Option<Preview>,
}

impl<'a, T> OptionTile<'a, T> {
    /// Create a tile with a visible and accessible label.
    pub fn new(value: T, label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            option: SelectOption::new(value, label),
            preview: None,
        }
    }

    /// Override the identity derived from the label. Use unique salts.
    pub fn id_salt(mut self, salt: impl egui::AsIdSalt) -> Self {
        self.option = self.option.id_salt(salt);
        self
    }

    /// Add a decorative icon.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.preview = Some(Preview::Icon(icon));
        self
    }

    /// Draw a proportional outline. A zero dimension is treated as one.
    pub fn aspect_ratio(mut self, width: u16, height: u16) -> Self {
        self.preview = Some(Preview::Ratio(width.max(1), height.max(1)));
        self
    }

    pub(in crate::widgets) fn swatch(mut self, color: egui::Color32) -> Self {
        self.preview = Some(Preview::Swatch(color));
        self
    }

    /// Keep the tile visible while skipping it during input.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.option.enabled = enabled;
        self
    }
}

/// Typed exclusive selection presented as a responsive grid of radio tiles.
///
/// The selected tile is the Tab stop. Arrow keys wrap in reading order and
/// select as they move. Home and End select the first and last enabled choice.
#[must_use = "Add this option tile group to a Ui"]
pub struct OptionTileGroup<'a, T> {
    id: IdSalt,
    value: &'a mut Option<T>,
    tiles: &'a [OptionTile<'a, T>],
    name: Cow<'a, str>,
    enabled: bool,
}

impl<'a, T: Clone + PartialEq> OptionTileGroup<'a, T> {
    /// Bind a stable ID, application-owned value and unique options.
    pub fn new(
        id: impl egui::AsIdSalt,
        value: &'a mut Option<T>,
        tiles: &'a [OptionTile<'a, T>],
    ) -> Self {
        Self {
            id: IdSalt::new(id),
            value,
            tiles,
            name: Cow::Borrowed("Options"),
            enabled: true,
        }
    }

    /// Name the radio group for assistive technology.
    pub fn accessible_name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = name.into();
        self
    }

    /// Disable the group, honoring any disabled ancestor.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn show(&mut self, ui: &mut Ui) -> bool {
        let root = ui.scope_id();
        let enabled: Vec<_> = self
            .tiles
            .iter()
            .filter(|tile| tile.option.enabled)
            .map(|tile| root.with(tile.option.id))
            .collect();
        let navigated = navigation::navigate(ui, &enabled, Axis::Both);
        let tab_stop = navigated
            .or_else(|| {
                self.tiles
                    .iter()
                    .find(|tile| {
                        tile.option.enabled && self.value.as_ref() == Some(&tile.option.value)
                    })
                    .map(|tile| root.with(tile.option.id))
            })
            .or_else(|| enabled.first().copied());

        let grid = TileGrid::allocate(ui, self.tiles.len());
        let responses: Vec<_> = self
            .tiles
            .iter()
            .enumerate()
            .map(|(index, tile)| {
                let id = root.with(tile.option.id);
                let sense = if Some(id) == tab_stop {
                    Sense::click()
                } else {
                    Sense::CLICK
                };
                let rect = grid.cell(index);
                let mut child = ui.new_child(UiBuilder::new().id_salt(id).max_rect(rect));
                if !tile.option.enabled {
                    child.disable();
                }
                let response = child.interact(rect, id, sense);
                if response.has_focus() {
                    navigation::lock_arrows(ui, id, Axis::Both);
                    if response.gained_focus() {
                        response.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
                    }
                }
                (tile, response)
            })
            .collect();

        let picked = responses
            .iter()
            .find(|(_, response)| response.enabled() && response.clicked());
        if let Some((_, response)) = picked {
            response.request_focus();
        }
        let next = picked.or_else(|| {
            responses
                .iter()
                .find(|(_, response)| Some(response.id) == navigated)
        });
        let changed = next.is_some_and(|(tile, _)| {
            if self.value.as_ref() == Some(&tile.option.value) {
                return false;
            }
            *self.value = Some(tile.option.value.clone());
            true
        });

        let theme = Theme::from_context(ui.ctx());
        for (tile, response) in responses {
            let selected = self.value.as_ref() == Some(&tile.option.value);
            response.widget_info(|| {
                WidgetInfo::selected(
                    Role::RadioButton,
                    response.enabled(),
                    selected,
                    tile.option.label.as_ref(),
                )
            });
            if ui.is_rect_visible(response.rect) {
                paint(ui, theme, tile, &response, selected);
            }
        }
        changed
    }
}

impl<T: Clone + PartialEq> Widget for OptionTileGroup<'_, T> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let id = ui.make_persistent_id(("option-tile-group", self.id));
        let builder = UiBuilder::new()
            .scope_id(id)
            .accessibility_role(Role::RadioGroup);
        let interactive =
            self.enabled && ui.memory(|memory| memory.allows_interaction(ui.layer_id()));
        let builder = if interactive {
            builder
        } else {
            builder.disabled()
        };
        let group = ui.scope_builder(builder, |ui| self.show(ui));
        let mut response = group.response;
        response.widget_info(|| {
            WidgetInfo::labeled(Role::RadioGroup, response.enabled(), self.name.as_ref())
        });
        if group.inner {
            response.mark_changed();
        }
        response
    }
}

struct TileGrid {
    rect: Rect,
    columns: usize,
    width: f32,
}

impl TileGrid {
    fn allocate(ui: &mut Ui, len: usize) -> Self {
        let available = ui.available_width().min(
            control::OPTION_TILE_WIDTH * len.max(1) as f32
                + space::SM * len.saturating_sub(1) as f32,
        );
        let fits =
            ((available + space::SM) / (control::OPTION_TILE_WIDTH + space::SM)).floor() as usize;
        let columns = fits.clamp(1, len.max(1));
        let width = (available - (columns - 1) as f32 * space::SM) / columns as f32;
        let rows = len.div_ceil(columns);
        let height =
            rows as f32 * control::OPTION_TILE_HEIGHT + rows.saturating_sub(1) as f32 * space::SM;
        let (rect, _) = ui.allocate_exact_size(vec2(available, height), Sense::hover());
        Self {
            rect,
            columns,
            width,
        }
    }

    fn cell(&self, index: usize) -> Rect {
        let x = index % self.columns;
        let y = index / self.columns;
        Rect::from_min_size(
            self.rect.min
                + vec2(
                    x as f32 * (self.width + space::SM),
                    y as f32 * (control::OPTION_TILE_HEIGHT + space::SM),
                ),
            vec2(self.width, control::OPTION_TILE_HEIGHT),
        )
    }
}

fn paint<T>(ui: &Ui, theme: Theme, tile: &OptionTile<'_, T>, response: &Response, selected: bool) {
    let p = theme.palette;
    let rect = response.rect;
    let mut painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(rect));
    // A disabled choice can still be the selection. Keep its fill and dim it
    // as a disabled group already does, so the choice stays readable.
    if selected && !response.enabled() && ui.is_enabled() {
        painter.multiply_opacity(ui.visuals().disabled_alpha());
    }
    let (fill, ink) = if selected {
        (p.foreground, p.background)
    } else if !response.enabled() {
        (p.muted, p.muted_foreground)
    } else if response.hovered() {
        (p.muted, p.foreground)
    } else {
        (p.background, p.foreground)
    };
    painter.rect(
        rect,
        0,
        fill,
        Stroke::new(border::STANDARD, style::inherited_border(ui)),
        StrokeKind::Inside,
    );
    let size = space::XXL.min(rect.width());
    if let Some(preview) = tile.preview {
        let preview_box = Rect::from_center_size(
            pos2(rect.center().x, rect.top() + space::XXL),
            vec2(size, size),
        );
        match preview {
            Preview::Icon(icon) => icon.paint(&painter, preview_box, ink),
            Preview::Ratio(w, h) => {
                let shape = vec2(f32::from(w), f32::from(h)) * (size / f32::from(w.max(h)));
                painter.rect_stroke(
                    Rect::from_center_size(preview_box.center(), shape),
                    0,
                    Stroke::new(border::THIN, ink),
                    StrokeKind::Inside,
                );
            }
            Preview::Swatch(color) => {
                painter.rect(
                    preview_box,
                    0,
                    color,
                    Stroke::new(border::THIN, ink),
                    StrokeKind::Inside,
                );
            }
        }
    }
    paint_label(ui, theme, tile, &painter, rect, ink);
    paint_focus_inside(
        ui,
        response,
        if selected { p.background } else { p.primary },
    );
}

fn paint_label<T>(
    ui: &Ui,
    theme: Theme,
    tile: &OptionTile<'_, T>,
    painter: &egui::Painter,
    rect: Rect,
    ink: egui::Color32,
) {
    let swatch = matches!(tile.preview, Some(Preview::Swatch(_)));
    let mut job = Text::new(tile.option.label.replace(['\r', '\n'], " "))
        .size(if swatch { TextSize::Xs } else { TextSize::Sm })
        .weight(Weight::SemiBold)
        .color(TextColor::Custom(ink))
        .layout_job(&theme, f32::INFINITY);
    job.wrap =
        egui::text::TextWrapping::truncate_at_width((rect.width() - space::SM * 2.0).max(0.0));
    if swatch {
        job.wrap.max_rows = 2;
        job.wrap.break_anywhere = false;
    }
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let center_y = if tile.preview.is_some() {
        rect.bottom() - space::XL
    } else {
        rect.center().y
    };
    painter.galley(
        pos2(rect.center().x, center_y) - galley.size() / 2.0,
        galley,
        ink,
    );
}
