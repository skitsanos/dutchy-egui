use crate::{ColumnWidth, tokens::space};
use egui::{Align, Id, Layout, Rect, Ui, UiBuilder};

pub(super) fn show<P, R>(
    ui: &mut Ui,
    preview: impl FnOnce(&mut Ui) -> P,
    body: impl FnOnce(&mut Ui) -> R,
) -> (P, R) {
    let width = ui.available_width();
    let preview_min = ColumnWidth::Compact.points();
    let form_min = ColumnWidth::Standard.points();
    let preview_id = ui.make_persistent_id(("modal-split", "preview"));
    let form_id = ui.make_persistent_id(("modal-split", "form"));
    if width < preview_min + form_min + space::LG {
        return (
            pane(ui, preview_id, width, preview),
            pane(ui, form_id, width, body),
        );
    }

    let available = width - space::LG;
    let preview_width = (available * 0.4).clamp(preview_min, available - form_min);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = space::LG;
        (
            pane(ui, preview_id, preview_width, preview),
            pane(ui, form_id, available - preview_width, body),
        )
    })
    .inner
}

fn pane<R>(ui: &mut Ui, id: Id, width: f32, body: impl FnOnce(&mut Ui) -> R) -> R {
    let mut rect = ui.available_rect_before_wrap();
    rect.max.x = rect.left() + width;
    let mut child = ui.new_child(
        UiBuilder::new()
            .scope_id(id)
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_width(width);
    child.set_clip_rect(child.clip_rect().intersect(Rect::from_x_y_ranges(
        rect.x_range(),
        child.clip_rect().y_range(),
    )));
    let result = body(&mut child);
    rect.max.y = child.min_rect().bottom();
    ui.advance_cursor_after_rect(rect);
    result
}
