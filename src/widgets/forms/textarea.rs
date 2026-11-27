use super::{Input, style, textarea_resize::Resize};
use crate::{
    ControlSize, Text, TextColor, TextSize, Theme,
    tokens::{border, control},
};
use egui::{Response, Sense, Ui, UiBuilder, Widget};
use std::{borrow::Cow, ops::RangeInclusive};

/// Multiline editor with optional Unicode scalar counting.
#[must_use = "Add the textarea to a Ui"]
pub struct Textarea<'a> {
    input: Input<'a>,
    show_count: bool,
    resize: Option<Resize<'a>>,
}

impl<'a> Textarea<'a> {
    /// Bind a stable editor ID to an application-owned value.
    pub fn new(id: impl egui::AsIdSalt, value: &'a mut String) -> Self {
        let mut input = Input::new(id, value);
        input.multiline = true;
        input.rows = control::TEXTAREA_ROWS;
        Self {
            input,
            show_count: false,
            resize: None,
        }
    }
    /// Empty-state hint.
    pub fn placeholder(mut self, hint: impl Into<Cow<'a, str>>) -> Self {
        self.input = self.input.placeholder(hint);
        self
    }
    /// Name for standalone use without Field.
    pub fn accessible_name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.input = self.input.accessible_name(name);
        self
    }
    /// Shared typography/control-size tier.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.input = self.input.size(size);
        self
    }
    /// Disable interaction.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.input = self.input.enabled(enabled);
        self
    }
    /// Keep focus/selection/copy while preventing edits.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.input = self.input.read_only(read_only);
        self
    }
    /// Count Unicode scalar values consistently with the editing limit.
    pub fn show_count(mut self, show: bool) -> Self {
        self.show_count = show;
        self
    }
    /// Editing limit; does not truncate externally supplied values.
    pub fn char_limit(mut self, limit: usize) -> Self {
        self.input = self.input.char_limit(limit);
        self
    }
    /// Visible rows, with a 120-point minimum height.
    pub fn rows(mut self, rows: usize) -> Self {
        self.input.rows = rows.max(1);
        self
    }
    /// Preferred outer width.
    pub fn width(mut self, width: f32) -> Self {
        self.input = self.input.width(width);
        self
    }

    /// Add a vertical resize grip and bind the viewport height in logical points.
    /// The viewport scrolls long drafts. Resize gestures only change the height.
    pub fn resizable(mut self, height: &'a mut f32, limits: RangeInclusive<f32>) -> Self {
        self.resize = Some(Resize { height, limits });
        self
    }
}

impl Widget for Textarea<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        if let Some(resize) = self.resize.take() {
            return self.show_resizable(ui, resize);
        }
        let limit = self.input.limit;
        let (response, count) = self.input.render(ui);
        if self.show_count {
            show_count(ui, &response, count, limit);
        }
        response
    }
}

impl Textarea<'_> {
    fn show_resizable(self, ui: &mut Ui, mut resize: Resize<'_>) -> Response {
        resize.normalize();
        let width = self.input.preferred_width(ui).max(0.0);
        let name = self.input.resize_name();
        let limit = self.input.limit;
        let (input, counted) = (self.input, self.show_count);
        ui.allocate_ui_with_layout(
            egui::vec2(width, *resize.height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(width);
                let (response, count) = viewport(ui, input, width, *resize.height);
                ui.allocate_ui_with_layout(
                    egui::vec2(width, control::TEXTAREA_RESIZE_GRIP),
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        resize.grip(ui, &response, &name);
                        if counted {
                            show_count(ui, &response, count, limit);
                        }
                    },
                );
                response
            },
        )
        .inner
    }
}

/// The frame stays around the viewport while the editor scrolls inside it,
/// so every edge and the focus outline remain visible for long drafts.
fn viewport(ui: &mut Ui, mut input: Input<'_>, width: f32, height: f32) -> (Response, usize) {
    let (slot, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    let inner = slot.shrink(border::STANDARD.min(height / 2.0));
    let id = input.editor_id(ui);
    let enabled = ui.is_enabled() && input.is_enabled();
    // The editor dims itself when disabled, so only the frame is dimmed here.
    // A disabled parent has already dimmed this child.
    let mut frame = ui.new_child(UiBuilder::new().max_rect(slot));
    if ui.is_enabled() && !enabled {
        frame.disable();
    }
    style::paint_frame(&frame, slot, Theme::from_context(ui.ctx()));
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    let mut area = egui::ScrollArea::vertical()
        .id_salt(id.with("textarea-scroll"))
        .max_height(inner.height())
        .min_scrolled_height(0.0)
        .auto_shrink([false, false]);
    if !enabled {
        area = area.scroll_source(egui::scroll_area::ScrollSource::NONE);
    }
    input.fit_viewport(inner.height());
    let (mut response, count) = area.show(&mut child, |ui| input.render(ui)).inner;
    response.rect = slot;
    response.interact_rect = slot.intersect(ui.clip_rect());
    // Reveal the frame in the enclosing scroll area after the editor has
    // handled caret scrolling inside its own viewport.
    if response.gained_focus() {
        response.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
    }
    style::finish(ui, &response);
    (response, count)
}

fn show_count(ui: &mut Ui, response: &Response, count: usize, limit: Option<usize>) {
    let caption = limit.map_or_else(
        || format!("{count} characters"),
        |max| format!("{count} / {max}"),
    );
    ui.add(
        Text::new(caption.clone())
            .size(TextSize::Xs)
            .color(TextColor::Muted),
    );
    response
        .ctx
        .accesskit_node_builder(response.id, |node| node.set_description(caption));
}
