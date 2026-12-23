//! Bound the first read of a large, unfocused document. The host always
//! owns the complete string. Only the passive first screen uses a prefix.
use super::{EditorResponse, MarkdownEditor, projection};
use dutchy_egui::egui::{self, Ui};
use pulldown_cmark::{BrokenLink, Options, Parser};

const LARGE: usize = 64 * 1024;
const SAMPLE: usize = 8 * 1024;

impl MarkdownEditor {
    pub(super) fn opening_len(&mut self, ui: &Ui, text: &str) -> Option<usize> {
        if text.len() < LARGE
            || self.source_mode
            || self.selection.is_some()
            || self.snapshot.len() == text.len()
            || needs_document(ui, self.id.with("document"))
        {
            return None;
        }
        let sample = &text[..text.floor_char_boundary(SAMPLE)];
        // Validate the lookahead as well as the displayed text. A host
        // change directly after a list can invalidate its boundary.
        if self.opening_sample == sample
            && let Some(p) = &self.projection
        {
            let needed = ui.clip_rect().bottom() - ui.cursor().top();
            return (needed < p.galley.rect.height() * 0.75).then_some(self.snapshot.len());
        }
        if ui.cursor().top() < ui.clip_rect().top() {
            return None;
        }
        let end = projection::first_group(sample)?;
        let prefix = &sample[..end];
        // Definitions anywhere in the unread tail can resolve a shortcut
        // or reference link in the opening paragraphs.
        if unresolved(prefix) {
            return None;
        }
        self.opening_sample.clear();
        self.opening_sample.push_str(sample);
        // The lookahead contributes to the height even if the opening
        // group itself did not change.
        self.projection = None;
        Some(end)
    }

    pub(super) fn show_opening(
        &mut self,
        ui: &mut Ui,
        text: &mut String,
        end: usize,
    ) -> EditorResponse {
        let needed = ui.clip_rect().bottom() - ui.cursor().top();
        let mut prefix = text[..end].to_owned();
        let response = self.show_document(ui, &mut prefix);
        // Preserve the tail even if the host synthesizes a widget click.
        if response.changed {
            text.replace_range(..end, &prefix);
            self.opening_sample.clear();
            return response;
        }
        let projection = self.projection.as_mut().unwrap();
        let height = projection.galley.rect.height();
        if height <= needed {
            // A wide window or very dense block can exhaust the sample.
            ui.ctx()
                .request_discard("Measure more Markdown to fill the viewport");
        }
        let space = projection.opening_space(&self.opening_sample, text.len());
        ui.allocate_space(egui::vec2(
            0.,
            (space - ui.spacing().item_spacing.y).max(0.),
        ));
        response
    }
}

fn needs_document(ui: &Ui, id: egui::Id) -> bool {
    if ui.ctx().has_accesskit_node(egui::accesskit_root_id()) || ui.memory(|m| m.has_focus(id)) {
        return true;
    }
    let area = ui.available_rect_before_wrap().intersect(ui.clip_rect());
    ui.input(|i| {
        ((i.pointer.any_down() || i.pointer.any_released())
            && i.pointer.interact_pos().is_some_and(|p| area.contains(p)))
            || i.events
                .iter()
                .any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))
    })
}

fn unresolved(prefix: &str) -> bool {
    if !prefix.contains('[') {
        return false;
    }
    let mut missing = false;
    let callback = |_: BrokenLink<'_>| {
        missing = true;
        None
    };
    Parser::new_with_broken_link_callback(
        prefix,
        Options::ENABLE_TASKLISTS | Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH,
        Some(callback),
    )
    .for_each(drop);
    missing
}

#[cfg(test)]
mod tests {
    use super::*;
    use dutchy_egui::Theme;

    fn context() -> egui::Context {
        let ctx = egui::Context::default();
        dutchy_egui::install(&ctx, Theme::default());
        ctx
    }

    fn frame(ctx: &egui::Context, editor: &mut MarkdownEditor, text: &mut String, height: f32) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(480., height),
            )),
            ..Default::default()
        };
        ctx.run_ui(input, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                assert!(!editor.show(ui, text).changed);
            });
        })
        .textures_delta
        .clear();
    }

    const NOTE: &str = "## Café 🛶\n\n- [ ] Bell\n- [x] Ramp\n\nSee [map](notes://map).\n\n";

    #[test]
    fn opening_storage_is_bounded_and_focus_reads_the_latest_tail() {
        let ctx = context();
        for repeats in [1200, 3200, 16000] {
            let mut editor = MarkdownEditor::new(repeats);
            let mut text = NOTE.repeat(repeats);
            for _ in 0..2 {
                frame(&ctx, &mut editor, &mut text, 500.);
                assert!(editor.snapshot.len() < SAMPLE);
                assert!(editor.projection.as_ref().unwrap().galley.end().index.0 < SAMPLE);
                assert!(text.starts_with(&editor.snapshot));
            }
            text.push_str("Last 🛶");
            ctx.memory_mut(|m| m.request_focus(editor.id.with("document")));
            frame(&ctx, &mut editor, &mut text, 500.);
            assert_eq!(editor.snapshot, text);
            assert_eq!(
                editor.projection.as_ref().unwrap().galley.end().index.0,
                text.chars().count()
            );
        }
    }

    #[test]
    fn references_beyond_the_sample_resolve_on_first_paint() {
        let ctx = context();
        let mut editor = MarkdownEditor::new("reference");
        let mut text = format!(
            "[map]\n\n{}\n[map]: notes://last\n",
            "ordinary prose\n\n".repeat(4200)
        );
        frame(&ctx, &mut editor, &mut text, 400.);
        assert_eq!(
            editor.projection.as_ref().unwrap().links_at(1)[0].href,
            "notes://last"
        );
    }

    #[test]
    fn accessibility_and_tall_viewports_receive_the_whole_document() {
        for access in [true, false] {
            let ctx = context();
            if access {
                ctx.enable_accesskit();
            }
            let mut editor = MarkdownEditor::new("entire");
            let mut text = NOTE.repeat(1200);
            frame(
                &ctx,
                &mut editor,
                &mut text,
                if access { 400. } else { 8500. },
            );
            assert_eq!(editor.snapshot.len(), text.len());
        }
    }

    #[test]
    fn plain_and_fenced_openings_bound_the_first_read_and_promote_on_focus() {
        for mut text in [
            "élève by the water ".repeat(6000),
            format!("~~~rust\n{}~~~", "let x = 5;\n".repeat(9000)),
        ] {
            let ctx = context();
            let mut editor = MarkdownEditor::new("one");
            frame(&ctx, &mut editor, &mut text, 500.);
            assert!(editor.snapshot.len() < SAMPLE);
            let p = editor.projection.as_mut().unwrap();
            let height =
                p.galley.rect.height() + p.opening_space(&editor.opening_sample, text.len());
            ctx.memory_mut(|m| m.request_focus(editor.id.with("document")));
            frame(&ctx, &mut editor, &mut text, 500.);
            assert_eq!(editor.snapshot, text);
            let p = editor.projection.as_ref().unwrap();
            assert!((height - p.galley.rect.height()).abs() < height * 0.03);
        }
    }
}
