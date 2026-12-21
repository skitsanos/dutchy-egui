use dutchy_egui::egui::{
    self, Key, Modifiers, RichText, Ui,
    text::{CCursor, CCursorRange},
};
use dutchy_egui::{
    ControlSize, fonts,
    tokens::{Family, TextSize, Weight, space},
};

pub fn toolbar(ui: &mut Ui, source: &mut bool, focused: bool) -> Option<&'static str> {
    let mut action = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().interact_size.y = ControlSize::Small.height();
        ui.spacing_mut().button_padding.x = space::SM;
        for (label, key, marker) in [
            (
                RichText::new("Bold").font(fonts::font_id(
                    Family::Body,
                    Weight::Bold,
                    TextSize::Sm.points(),
                )),
                Key::B,
                "**",
            ),
            (RichText::new("Italic").italics(), Key::I, "*"),
            (RichText::new("Code").monospace(), Key::E, "`"),
        ] {
            let shortcut = egui::KeyboardShortcut::new(Modifiers::COMMAND, key);
            let clicked = ui
                .add(egui::Button::new(label).frame_when_inactive(false))
                .on_hover_text(ui.ctx().format_shortcut(&shortcut))
                .clicked();
            if clicked || (focused && ui.input_mut(|i| i.consume_shortcut(&shortcut))) {
                action = Some(marker);
            }
        }
        let toggle = if *source { "Live view" } else { "Edit source" };
        if ui.button(toggle).clicked() {
            *source = !*source;
        }
    });
    action
}

pub fn byte(text: &str, index: usize) -> usize {
    text.char_indices()
        .nth(index)
        .map_or(text.len(), |(i, _)| i)
}

/// Keep selection on the payload, so the same command toggles the wrapper.
pub fn wrap(text: &mut String, selection: CCursorRange, marker: &str) -> CCursorRange {
    let range = selection.as_sorted_char_range();
    let (start, end) = super::emphasis::toggle(
        text,
        byte(text, range.start.0),
        byte(text, range.end.0),
        marker,
    );
    let from = text[..start].chars().count();
    let to = from + text[start..end].chars().count();
    CCursorRange::two(CCursor::new(from), CCursor::new(to))
}
