//! The text of a Dutchy field: what egui's own text field lays out, with
//! every character on a glyph of its own (see [`fonts::layout_editable`]).
use crate::{
    ControlSize, fonts,
    tokens::{Family, Weight},
};
use egui::{
    FontId, Galley, TextBuffer, Ui, epaint::text::PASSWORD_REPLACEMENT_CHAR, text::LayoutJob,
};
use std::sync::Arc;

/// How a field shows its buffer.
#[derive(Clone, Copy, Default)]
pub(super) struct Shown {
    pub multiline: bool,
    pub password: bool,
}

/// The body face at a control's text size.
pub(super) fn font(size: ControlSize) -> FontId {
    fonts::font_id(Family::Body, Weight::Regular, size.text_size().points())
}

/// A layouter for `TextEdit::layouter`. Give the field the same `font`.
pub(super) fn layouter(
    font: FontId,
    shown: Shown,
) -> impl FnMut(&Ui, &dyn TextBuffer, f32) -> Arc<Galley> {
    move |ui, buffer, width| {
        let text = if shown.password {
            let hidden = buffer.as_str().chars().count();
            std::iter::repeat_n(PASSWORD_REPLACEMENT_CHAR, hidden).collect()
        } else {
            buffer.as_str().to_owned()
        };
        // Typed text keeps the resting colour in every state, as in egui.
        let visuals = ui.visuals();
        let color = visuals
            .override_text_color
            .unwrap_or_else(|| visuals.widgets.inactive.text_color());
        let mut job = if shown.multiline {
            LayoutJob::simple(text, font.clone(), color, width)
        } else {
            LayoutJob::simple_singleline(text, font.clone(), color)
        };
        // Hiding a trailing space while typing would make the caret stall.
        job.keep_trailing_whitespace = true;
        let row = ui.fonts_mut(|f| f.row_height(&font));
        let line = row + ui.spacing().extra_text_line_spacing;
        for section in &mut job.sections {
            section.format.line_height = Some(line);
        }
        fonts::layout_editable(ui, job)
    }
}
