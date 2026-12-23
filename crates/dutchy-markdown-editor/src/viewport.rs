//! TextEdit needs the entire galley for native cursor movement, selection,
//! IME and accessibility. Restrict only its paint command, after TextEdit
//! has added selection backgrounds but before tessellation reserves buffers.
use dutchy_egui::egui::{Galley, Rect, Shape, Ui, layers::ShapeIdx, text_edit::TextEditOutput};
use std::sync::Arc;

pub(super) fn begin(ui: &Ui) -> usize {
    let layer = ui.layer_id();
    ui.ctx()
        .graphics(|g| g.get(layer).map_or(0, |list| list.next_idx().0))
}

pub(super) fn finish(ui: &Ui, start: usize, output: &TextEditOutput) {
    let full = &output.galley;
    if ui
        .clip_rect()
        .contains_rect(full.rect.translate(output.galley_pos.to_vec2()))
    {
        return;
    }
    let layer = ui.layer_id();
    ui.ctx().graphics_mut(|g| {
        let Some(list) = g.get_mut(layer) else { return };
        for index in start..list.next_idx().0 {
            list.mutate_shape(ShapeIdx(index), |shape| {
                if let Shape::Text(text) = &mut shape.shape
                    && Arc::ptr_eq(&text.galley, full)
                    && let Some(view) = window(full, shape.clip_rect.translate(-text.pos.to_vec2()))
                {
                    text.galley = Arc::new(view);
                }
            });
        }
    });
}

fn window(full: &Galley, clip: Rect) -> Option<Galley> {
    // A neighbouring row on each edge covers glyph overhangs and rounding.
    let first = full
        .rows
        .partition_point(|r| r.rect().bottom() < clip.top())
        .saturating_sub(1);
    let end = (full
        .rows
        .partition_point(|r| r.rect().top() <= clip.bottom())
        + 1)
    .min(full.rows.len());
    if first >= end || (first == 0 && end == full.rows.len()) {
        return None;
    }
    // Start with an empty row list to avoid cloning the whole document.
    // Keep absolute positions relative to the original text origin.
    let mut view = Galley::concat(full.job.clone(), &[], full.pixels_per_point);
    view.elided = true;
    view.rect = full.rect;
    view.rows.extend_from_slice(&full.rows[first..end]);
    for row in &view.rows {
        view.mesh_bounds |= row.visuals.mesh_bounds.translate(row.pos.to_vec2());
        view.num_vertices += row.visuals.mesh.vertices.len();
        view.num_indices += row.visuals.mesh.indices.len();
    }
    Some(view)
}
