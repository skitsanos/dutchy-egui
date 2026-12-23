//! Task markers occupy three blank monospace characters in the galley.
//! Keep the checkbox over the marker, leaving its label selectable as prose.
use dutchy_egui::{
    Theme,
    egui::{
        self, Rect, Sense, Stroke, StrokeKind, Ui, WidgetInfo, accesskit::Role, text::CharIndex,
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

pub(super) struct Marker {
    pub offset: usize,
    center: egui::Vec2,
    prefix: std::ops::Range<usize>,
}

// Build this sorted index once per layout. In particular scrolling to the
// last checkbox must not require traversing every preceding line.
pub(super) fn locate(
    galley: &egui::Galley,
    text: &str,
    offsets: impl Iterator<Item = usize>,
) -> Vec<Marker> {
    let mut markers = Vec::new();
    let mut index = 0;
    let mut prev = 0;
    let mut rows = galley.rows.iter().peekable();
    let mut row_start = 0;
    for offset in offsets {
        index += text[prev..offset].chars().count();
        prev = offset;
        while let Some(row) = rows.next_if(|row| row_start + row.glyphs.len() < index) {
            row_start += row.char_count_including_newline().0;
        }
        let Some(row) = rows.peek() else { break };
        let x = row.pos.x + row.x_offset(CharIndex(index - row_start));
        let line = crate::lists::line_start(text, offset);
        let start = index - text[line..offset].chars().count();
        let gap = text[offset + 3..]
            .chars()
            .take_while(|c| matches!(c, ' ' | '\t'))
            .count();
        markers.push(Marker {
            prefix: start..index + 3 + gap,
            offset,
            center: vec2(x + control::INDICATOR / 2.0, row.rect().center().y),
        });
    }
    markers
}

fn visible<'a>(ui: &Ui, output: &TextEditOutput, tasks: &'a [Marker]) -> &'a [Marker] {
    // Keep the entire focus order available during keyboard traversal,
    // with an active accessibility tree or while a checkbox owns focus.
    let id = output.response.id;
    if ui.ctx().has_accesskit_node(id)
        || ui.input(|i| i.key_pressed(egui::Key::Tab))
        || ui.memory(|m| m.focused().is_some_and(|f| f != id))
    {
        return tasks;
    }
    let clip = ui
        .clip_rect()
        .expand(control::INDICATOR / 2.)
        .translate(-output.galley_pos.to_vec2());
    let first = tasks.partition_point(|t| t.center.y < clip.top());
    let end = tasks.partition_point(|t| t.center.y <= clip.bottom());
    &tasks[first..end.max(first)]
}

pub fn show(ui: &mut Ui, output: &TextEditOutput, tasks: &[Marker], text: &str) -> Boxes {
    let mut boxes = Boxes::default();
    for marker in visible(ui, output, tasks) {
        let offset = marker.offset;
        let rect = Rect::from_center_size(
            output.galley_pos + marker.center,
            egui::Vec2::splat(control::INDICATOR),
        );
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
    if response.gained_focus() && !ui.is_rect_visible(rect) {
        response.scroll_to_me(None);
    }
    if !ui.is_rect_visible(rect) {
        return response;
    }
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

fn vertical_arrow(event: &egui::Event) -> bool {
    matches!(event, egui::Event::Key {
        key: egui::Key::ArrowUp | egui::Key::ArrowDown, pressed: true, modifiers, ..
    } if !modifiers.any() || *modifiers == egui::Modifiers::SHIFT)
}

// Vertical movement preserves screen x, which can resolve to a hidden bullet,
// indentation or any of the three slots under the checkbox. Keep the Shift
// anchor in source coordinates and move only the active end to the label.
pub fn navigate(ui: &Ui, output: &mut TextEditOutput, tasks: &[Marker]) {
    use egui::text::CCursor;
    if tasks.is_empty()
        || !output.response.has_focus()
        || output.response.changed()
        || !ui.input(|i| i.events.iter().any(vertical_arrow))
    {
        return;
    }
    let Some(mut range) = output.state.cursor.char_range() else {
        return;
    };
    let at = range.primary.index.0;
    let i = tasks.partition_point(|task| task.prefix.end <= at);
    let Some(task) = tasks.get(i).filter(|task| task.prefix.contains(&at)) else {
        return;
    };
    let caret = CCursor::new(task.prefix.end);
    if range.is_empty() {
        range.secondary = caret;
    }
    range.primary = caret;
    output.state.cursor.set_char_range(Some(range));
    output.state.clone().store(ui.ctx(), output.response.id);
    ui.ctx().request_repaint();
}
