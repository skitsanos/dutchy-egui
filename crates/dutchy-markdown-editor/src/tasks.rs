//! Task markers occupy three transparent monospace characters in the galley.
//! Keep the checkbox over the marker, leaving its label selectable as prose.
use dutchy_egui::{
    Theme,
    egui::{
        self, Rect, Sense, Stroke, StrokeKind, Ui, WidgetInfo, accesskit::Role, text::CCursor,
        text_edit::TextEditOutput, vec2,
    },
    interaction::paint_focus,
    tokens::{border, control},
};

#[derive(Default)]
pub struct Boxes {
    /// Byte offset of the mark that was toggled.
    pub toggled: Option<usize>,
    /// A pointer press is on a box, so the field below has released focus.
    pub pressed: bool,
}

pub fn show(ui: &mut Ui, output: &TextEditOutput, tasks: &[usize], text: &str) -> Boxes {
    let mut boxes = Boxes::default();
    let mut index = 0;
    let mut prev = 0;
    for &offset in tasks {
        index += text[prev..offset].chars().count();
        prev = offset;
        let cursor = output.galley.pos_from_cursor(CCursor::new(index));
        let side = control::INDICATOR;
        let center = output.galley_pos + vec2(cursor.left() + side / 2.0, cursor.center().y);
        let rect = Rect::from_center_size(center, vec2(side, side));
        let label = text[offset + 3..].lines().next().unwrap_or_default().trim();
        let checked = text.as_bytes()[offset + 1] != b' ';
        let id = output.response.id.with(("task", offset));
        let response = checkbox(ui, rect, id, label, checked);
        boxes.pressed |= response.is_pointer_button_down_on();
        if response.clicked() {
            boxes.toggled = Some(offset + 1);
        }
    }
    boxes
}

fn checkbox(ui: &mut Ui, rect: Rect, id: egui::Id, label: &str, checked: bool) -> egui::Response {
    let p = Theme::from_context(ui.ctx()).palette;
    // Sense the drag as well. A click-only box lets the press through to the
    // field, which then moves the caret into the hidden marker.
    let response = ui.interact(rect, id, Sense::click_and_drag());
    let clicked = response.clicked();
    let checked = checked ^ clicked;
    let label = if label.is_empty() { "Task" } else { label };
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), checked, label));
    let edge = if checked || response.hovered() {
        p.primary
    } else {
        p.foreground
    };
    let fill = if checked { p.primary } else { p.background };
    ui.painter().rect(
        rect,
        0,
        fill,
        Stroke::new(border::STANDARD, edge),
        StrokeKind::Inside,
    );
    if checked {
        let point = |x, y| rect.min + vec2(x * rect.width(), y * rect.height());
        ui.painter().add(egui::Shape::line(
            vec![point(0.2, 0.5), point(0.42, 0.72), point(0.8, 0.25)],
            Stroke::new(border::STANDARD, p.on_primary),
        ));
    }
    paint_focus(ui, &response, p.primary);
    response
}
