//! TextEdit adds selection backgrounds to each selected row via Arc::make_mut.
//! Let it own the empty offscreen meshes for the duration of show(), so it
//! can do that without cloning the underlying character buffers.
use super::{Arc, Galley, Projection, lazy};
use dutchy_egui::egui::{self, Ui, text::CCursorRange};

pub(crate) fn large(ui: &Ui, cursor: Option<CCursorRange>) -> bool {
    // Transferring all the rows costs more than copying a small selection.
    let extended = cursor.is_some_and(|c| c.primary.index.0.abs_diff(c.secondary.index.0) >= 8192);
    extended || ui.input(|input| {
        input.events.iter().any(|event| matches!(event,
            egui::Event::Key { key: egui::Key::A, pressed: true, modifiers, .. } if modifiers.command
        ))
    })
}

impl Projection {
    pub(crate) fn has_estimates(&self) -> bool {
        self.source.len() >= lazy::LAZY_BYTES && self.parts.iter().any(|p| p.rendered.estimated)
    }

    pub(crate) fn take_rows(&mut self) -> Arc<Galley> {
        for part in &mut self.parts {
            if part.rendered.estimated
                && let Some(r) = Arc::get_mut(&mut part.rendered)
            {
                for row in &mut Arc::make_mut(&mut r.galley).rows {
                    row.row = self.probe.rows[0].row.clone();
                }
            }
        }
        std::mem::replace(&mut self.galley, self.probe.clone())
    }

    // The painter already holds the visible window. Restore measured rows
    // from the cache and remove only the selection from logical rows.
    pub(crate) fn restore_rows(&mut self, painted: &mut Arc<Galley>) {
        std::mem::swap(&mut self.galley, painted);
        let mut rows = Arc::make_mut(&mut self.galley).rows.iter_mut();
        for part in &mut self.parts {
            if part.rendered.estimated
                && let Some(r) = Arc::get_mut(&mut part.rendered)
            {
                for local in &mut Arc::make_mut(&mut r.galley).rows {
                    let joined = rows.next().unwrap();
                    if !joined.visuals.mesh.vertices.is_empty() {
                        let visuals = &mut Arc::make_mut(&mut joined.row).visuals;
                        visuals.mesh.indices.clear();
                        visuals.mesh.vertices.clear();
                        visuals.mesh_bounds = egui::Rect::NOTHING;
                    }
                    local.row = joined.row.clone();
                }
            } else {
                for local in &part.rendered.galley.rows {
                    rows.next().unwrap().row = local.row.clone();
                }
            }
        }
        *painted = self.galley.clone();
    }
}
