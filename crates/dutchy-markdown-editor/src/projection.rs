//! Keep one TextEdit. Group complete Markdown blocks where possible and
//! preserve parser context when laying out slices of one large block.
mod blocks;
mod extent;
mod flow;
mod lazy;
pub(super) mod selection;

pub(super) fn first_group(sample: &str) -> Option<usize> {
    let ranges = blocks::ranges(sample, true);
    if ranges.len() > 1 {
        return Some(ranges[0].end);
    }
    flow::opening_prefix(sample)
}
use super::layout::Document;
pub(crate) use blocks::inline_change;
use dutchy_egui::{
    MarkdownLink,
    egui::{self, Galley, Ui, text::LayoutJob},
    fonts,
    tokens::{Family, Palette, TextSize, Weight},
};
pub(super) use lazy::Window;
use std::{ops::Range, sync::Arc};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum View {
    Source,
    Live { caret: Option<usize> },
}

impl View {
    fn local(self, range: &Range<usize>) -> Self {
        match self {
            Self::Source => Self::Source,
            Self::Live { caret } => Self::Live {
                caret: caret
                    .filter(|&at| range.start <= at && at <= range.end)
                    .map(|at| at - range.start),
            },
        }
    }
}

struct Rendered {
    estimated: bool,
    view: View,
    galley: Arc<Galley>,
    links: Vec<(Range<usize>, MarkdownLink)>,
    tasks: Vec<usize>,
    list_lines: Vec<usize>,
}

impl Rendered {
    fn new(source: &str, view: View, palette: Palette, ui: &Ui, width: f32) -> Self {
        let (mut job, links, tasks, list_lines) = match view {
            View::Source => (plain(source, palette), vec![], vec![], vec![]),
            View::Live { caret } => {
                let doc = Document::parse(source, caret);
                (
                    doc.job(source, palette, Some(ui)),
                    doc.links,
                    doc.tasks,
                    doc.list_lines,
                )
            }
        };
        job.wrap.max_width = width;
        Self {
            view,
            estimated: false,
            galley: fonts::layout_editable(ui, job),
            links,
            tasks,
            list_lines,
        }
    }
}

#[derive(Clone)]
struct Part {
    height: f32,
    top: f32,
    range: Range<usize>,
    rendered: Arc<Rendered>,
}

pub(super) struct Projection {
    flow: Option<Arc<flow::Flow>>,
    restart: Option<crate::lists::split::Split>,
    opening: Option<(usize, f32)>,
    source: String,
    view: View,
    palette: Palette,
    width: f32,
    parts: Vec<Part>,
    // Galleys refer to the current font atlas. Re-request a tiny job each
    // frame so egui's font replacement, viewport and atlas resets invalidate
    // our cache too, without cloning font data or keeping stale texture UVs.
    probe: Arc<Galley>,
    pub galley: Arc<Galley>,
    pub tasks: Vec<crate::tasks::Marker>,
}

impl Projection {
    #[cfg(test)]
    pub fn of<'a>(
        slot: &'a mut Option<Self>,
        source: &str,
        view: View,
        palette: Palette,
        ui: &Ui,
        width: f32,
    ) -> &'a Self {
        Self::in_window(
            slot,
            source,
            view,
            palette,
            ui,
            width,
            Window::new(ui).at(match view {
                View::Source => None,
                View::Live { caret } => caret,
            }),
        )
    }

    pub fn in_window<'a>(
        slot: &'a mut Option<Self>,
        source: &str,
        view: View,
        palette: Palette,
        ui: &Ui,
        width: f32,
        window: Window,
    ) -> &'a Self {
        let probe = ui.fonts_mut(|f| f.layout_job(plain("M", palette)));
        let mut old = slot.as_mut().filter(|p| {
            p.palette == palette
                && Arc::ptr_eq(&p.probe, &probe)
                && p.galley.pixels_per_point == ui.pixels_per_point()
                && matches!(p.view, View::Source) == matches!(view, View::Source)
        });
        let traversal = ui.input(|i| i.key_pressed(egui::Key::Tab));
        // A shared parse already knows every task, including those
        // inside estimated rows. Independent groups need discovery.
        let traversal = traversal
            && old
                .as_deref()
                .is_none_or(|p| p.flow.is_none() || p.source != source);
        let mut window = if traversal { Window::all() } else { window };
        if old.as_deref().is_none_or(|p| {
            p.width != width || p.view != view || p.source != source || !window.ready(p)
        }) {
            let anchor = old
                .as_deref()
                .filter(|p| p.source == source && p.view == view)
                .and_then(|p| window.pin(p));
            let layout = lazy::Layout {
                ui,
                palette,
                width,
                probe: &probe,
                window,
            };
            let updated = old.as_deref_mut().and_then(|p| {
                p.list_tail(&layout, source, view)
                    .or_else(|| p.refresh(&layout, source, view))
                    .or_else(|| p.split_line(&layout, source, view))
            });
            let (flow, parts) =
                updated.unwrap_or_else(|| layout.build(old.as_deref(), source, view));
            // The caret often moves without revealing new delimiters. Keep
            // the combined layout and task index when every local job matches.
            if old.is_some_and(|p| p.width == width && p.source == source && p.same_layout(&parts))
            {
                let held = slot.as_mut().unwrap();
                held.flow = flow;
                held.parts = parts;
                held.view = view;
                return held;
            }
            let offsets = parts
                .iter()
                .flat_map(|p| p.rendered.tasks.iter().map(|at| p.range.start + at));
            let galley = join(&parts, ui.pixels_per_point());
            if let Some(anchor) = anchor {
                anchor.restore(ui, &galley);
            }
            let tasks = match &flow {
                Some(flow) => crate::tasks::locate(&galley, source, flow.tasks().iter().copied()),
                None => crate::tasks::locate(&galley, source, offsets),
            };
            *slot = Some(Self {
                flow,
                restart: None,
                opening: None,
                source: source.into(),
                view,
                palette,
                width,
                probe,
                parts,
                galley,
                tasks,
            });
        }
        slot.as_ref().unwrap()
    }

    fn same_layout(&self, parts: &[Part]) -> bool {
        self.parts.len() == parts.len()
            && self.parts.iter().zip(parts).all(|(a, b)| {
                a.height == b.height
                    && (Arc::ptr_eq(&a.rendered, &b.rendered)
                        || (!a.rendered.estimated
                            && !b.rendered.estimated
                            && a.rendered.galley.job == b.rendered.galley.job))
            })
    }

    fn updated_ranges(&self, source: &str) -> Option<Vec<Range<usize>>> {
        if self.source == source {
            return Some(self.parts.iter().map(|p| p.range.clone()).collect());
        }
        let at = inline_change(&self.source, source)?;
        let delta = source.len() as isize - self.source.len() as isize;
        Some(
            self.parts
                .iter()
                .map(|part| {
                    let mut r = part.range.clone();
                    if r.start > at {
                        r.start = r.start.saturating_add_signed(delta);
                    }
                    if r.end >= at {
                        r.end = r.end.saturating_add_signed(delta);
                    }
                    r
                })
                .collect(),
        )
    }

    fn reuse(&self, source: &str, range: &Range<usize>, view: View) -> Option<&Part> {
        // Unchanged prefixes retain their absolute offset, unchanged suffixes
        // retain their distance from the end. Verify bytes before either reuse.
        let suffix = self.source.len().checked_sub(source.len() - range.start);
        [Some(range.start), suffix]
            .into_iter()
            .flatten()
            .find_map(|start| {
                let i = self
                    .parts
                    .binary_search_by_key(&start, |p| p.range.start)
                    .ok()?;
                let part = &self.parts[i];
                (part.rendered.view == view
                    && self.source[part.range.clone()] == source[range.clone()])
                .then_some(part)
            })
    }

    pub fn list_line(&self, source: &str, index: usize) -> Option<bool> {
        if self.view == View::Source || self.source != source {
            return None;
        }
        let at = super::commands::byte(source, index);
        let start = super::lists::line_start(source, at);
        if let Some(flow) = &self.flow {
            return Some(flow.list_line(start));
        }
        let i = self.parts.partition_point(|p| p.range.end < start);
        let part = self.parts.get(i)?;
        if part.rendered.estimated {
            return None;
        }
        Some(
            part.rendered
                .list_lines
                .binary_search(&(start - part.range.start))
                .is_ok(),
        )
    }

    pub fn links_at(&self, at: usize) -> Vec<MarkdownLink> {
        self.parts
            .iter()
            .filter(|part| part.range.contains(&at))
            .flat_map(|part| {
                part.rendered
                    .links
                    .iter()
                    .filter(move |(range, _)| range.contains(&(at - part.range.start)))
                    .map(|(_, link)| link.clone())
            })
            .collect()
    }
}

mod join;
use join::join;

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
            galley = Some(
                Projection::of(&mut None, text, view, palette, ui, 600.0)
                    .galley
                    .clone(),
            );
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

#[cfg(test)]
mod incremental;
