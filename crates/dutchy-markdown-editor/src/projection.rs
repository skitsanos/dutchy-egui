//! Parsing and styling dominate a frame in which nothing changed. Keep the
//! last projection and reuse it until the text, view, theme or scale differs.
use super::layout::Document;
use dutchy_egui::{
    MarkdownLink,
    egui::{Ui, text::LayoutJob},
    fonts,
    tokens::{Family, Palette, TextSize, Weight},
};
use std::ops::Range;

/// What the editor draws for the source text.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum View {
    /// The raw text in the code face.
    Source,
    /// Styled text. Syntax at the caret, a byte offset, is revealed.
    Live { caret: Option<usize> },
}

pub(super) struct Projection {
    source: String,
    view: View,
    palette: Palette,
    scale: f32,
    /// Styled text. The caller supplies the wrap width of each frame.
    pub job: LayoutJob,
    pub links: Vec<(Range<usize>, MarkdownLink)>,
    /// Byte offsets of task markers.
    pub tasks: Vec<usize>,
}

impl Projection {
    /// Return the projection held in `slot`, rebuilding it only when stale.
    pub fn of<'a>(
        slot: &'a mut Option<Self>,
        source: &str,
        view: View,
        palette: Palette,
        ui: &Ui,
        width: f32,
    ) -> &'a Self {
        let scale = ui.pixels_per_point();
        let stale = slot.as_ref().is_none_or(|held| {
            held.view != view
                || held.scale != scale
                || held.palette != palette
                || held.source != source
        });
        if stale {
            *slot = None;
        }
        slot.get_or_insert_with(|| {
            let (mut job, links, tasks) = match view {
                View::Source => (plain(source, palette), vec![], vec![]),
                View::Live { caret } => {
                    let doc = Document::parse(source, caret);
                    (doc.job(source, palette, Some(ui)), doc.links, doc.tasks)
                }
            };
            // A selection follows single characters only when each has a
            // glyph of its own. Splitting does not depend on the width; this
            // frame's width lets the frame reuse the layout made here.
            job.wrap.max_width = width;
            let galley = fonts::layout_editable(ui, job);
            Self {
                job: LayoutJob::clone(&galley.job),
                links,
                tasks,
                source: source.to_owned(),
                view,
                palette,
                scale,
            }
        })
    }
}

fn plain(source: &str, palette: Palette) -> LayoutJob {
    let font = fonts::font_id(Family::Mono, Weight::Regular, TextSize::Sm.points());
    LayoutJob::simple(source.to_owned(), font, palette.foreground, f32::INFINITY)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dutchy_egui::{
        Theme,
        egui::{self, Galley},
    };
    use std::sync::Arc;

    /// The galley of `text` in `view`, as the editor lays it out.
    fn galley(text: &str, view: View) -> Arc<Galley> {
        let ctx = egui::Context::default();
        dutchy_egui::install(&ctx, Theme::default());
        let mut galley = None;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let palette = Theme::from_context(ui.ctx()).palette;
            let job = Projection::of(&mut None, text, view, palette, ui, 600.0)
                .job
                .clone();
            galley = Some(ui.fonts_mut(|f| f.layout_job(job)));
        });
        output.textures_delta.clear();
        galley.expect("the frame ran")
    }

    /// Whether every ASCII character is drawn by a glyph of its own.
    fn apart(galley: &Galley) -> bool {
        let mut glyphs = galley.rows.iter().flat_map(|row| row.glyphs.iter());
        glyphs.all(|g| !g.chr.is_ascii_graphic() || !g.uv_rect.is_nothing())
    }

    #[test]
    fn source_view_draws_each_character_by_itself() {
        for text in ["***a** x **b***", "a != b -> c", "<!-- note --> ---"] {
            assert!(apart(&galley(text, View::Source)), "{text:?}");
        }
    }

    #[test]
    fn live_view_draws_each_character_by_itself() {
        for text in [
            "a -> b and c <-- d",
            "# Office attic -> shuffle",
            "`a != b` and `x->y`",
            "```\nif a != b { a -> b }\n```",
            "**Office** *a->b*",
        ] {
            assert!(apart(&galley(text, View::Live { caret: None })), "{text:?}");
        }
        // Each letter of a heading is a caret stop of its own.
        let galley = galley("# Office", View::Live { caret: Some(0) });
        let stops: Vec<f32> = galley.rows[0].glyphs.iter().map(|g| g.pos.x).collect();
        assert!(stops.windows(2).all(|w| w[0] < w[1]), "{stops:?}");
    }

    #[test]
    fn plain_text_stays_one_shaping_run() {
        let plain = "Plain words, kept (whole) in 1 run.";
        for view in [View::Source, View::Live { caret: None }] {
            assert_eq!(galley(plain, view).job.sections.len(), 1);
        }
    }
}
