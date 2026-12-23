//! Keep native document coordinates while deferring shaping and meshes.
//! Distant groups carry source characters in logical rows. Only the vertical
//! space for soft wraps is estimated. A row is measured before it is painted.
use super::{Galley, Palette, Part, Projection, Rendered, Ui, View, extent, flow::Flow, plain};
use dutchy_egui::egui::{self, Rect};
use std::{ops::Range, sync::Arc};

pub(super) const LAZY_BYTES: usize = 32 * 1024;

#[derive(Clone, Copy)]
pub(crate) struct Window {
    top: f32,
    pub(super) bottom: f32,
    caret: Option<usize>,
    origin: f32,
    anchor: Option<usize>,
}

impl Window {
    pub(super) fn all() -> Self {
        Self {
            top: f32::NEG_INFINITY,
            bottom: f32::INFINITY,
            caret: None,
            origin: 0.,
            anchor: None,
        }
    }

    pub(crate) fn new(ui: &Ui) -> Self {
        let y = ui.cursor().min.y;
        let clip = ui.clip_rect();
        // Preload a few rows on either side for wheel and drag input.
        let pad = clip.height().max(0.) * 0.125;
        Self {
            top: clip.top() - y - pad,
            bottom: clip.bottom() - y + pad,
            caret: None,
            origin: clip.top() - y,
            anchor: None,
        }
    }

    pub(crate) fn at(mut self, caret: Option<usize>) -> Self {
        self.caret = caret;
        self
    }

    pub(super) fn needs(&self, range: &Range<usize>, top: f32, height: f32) -> bool {
        (top <= self.bottom && top + height >= self.top)
            || self
                .anchor
                .is_some_and(|at| range.start <= at && at <= range.end)
            || self
                .caret
                .is_some_and(|at| range.start <= at && at <= range.end)
    }

    // A pixel offset denotes different text after wrapping changes. Pin
    // the first visible character, including its partial-row offset.
    pub(super) fn pin(&mut self, old: &Projection) -> Option<Anchor> {
        if self.origin <= 0.
            || self.origin >= old.galley.rect.bottom()
            || old.source.len() < LAZY_BYTES
        {
            return None;
        }
        let line = old.galley.cursor_from_pos(egui::vec2(0., self.origin));
        let at = crate::commands::byte(&old.source, line.index.0);
        let i = old.parts.partition_point(|p| p.range.end < at);
        if old.parts.get(i)?.rendered.estimated {
            return None;
        }
        self.anchor = Some(at);
        Some(Anchor {
            line,
            top: old.galley.pos_from_cursor(line).top(),
        })
    }

    pub(super) fn ready(self, p: &Projection) -> bool {
        p.parts
            .iter()
            .all(|part| !part.rendered.estimated || !self.needs(&part.range, part.top, part.height))
    }
}

pub(super) struct Anchor {
    line: egui::text::CCursor,
    top: f32,
}

impl Anchor {
    pub fn restore(self, ui: &Ui, galley: &Galley) {
        let delta = self.top - galley.pos_from_cursor(self.line).top();
        if delta.abs() * ui.pixels_per_point() >= 1. {
            ui.scroll_with_delta_animation(
                egui::vec2(0., delta),
                egui::style::ScrollAnimation::none(),
            );
            ui.ctx()
                .request_discard("Keep the top Markdown row visible after reflow");
        }
    }
}

pub(super) struct Layout<'a> {
    pub ui: &'a Ui,
    pub palette: Palette,
    pub width: f32,
    pub probe: &'a Galley,
    pub window: Window,
}

impl Layout<'_> {
    pub fn build(
        &self,
        old: Option<&Projection>,
        source: &str,
        view: View,
    ) -> (Option<Arc<Flow>>, Vec<Part>) {
        if let Some(flow) = Flow::for_document(old, source, view) {
            let parts = flow.build(self, old, source, view);
            return (Some(flow), parts);
        }
        let prior = old.filter(|p| p.flow.is_none());
        // Scrolling only changes which groups are exact. Reuse the index
        // directly, without searching by offset and comparing every slice.
        if let Some(p) = prior
            && p.width == self.width
            && p.view == view
            && p.source == source
        {
            let mut parts = p.parts.clone();
            self.balance(&mut parts, source, p.galley.rect.height());
            return (None, parts);
        }
        let ranges = prior
            .and_then(|p| p.updated_ranges(source))
            .unwrap_or_else(|| super::blocks::ranges(source, view != View::Source));
        // A safe Markdown boundary can be arbitrarily far away. Keep
        // one parse for the entire note and cut only the display jobs.
        if let View::Live { caret } = view
            && ranges.iter().any(|r| r.len() >= LAZY_BYTES)
        {
            let flow = Flow::structured(source, caret);
            let parts = flow.build(self, old, source, view);
            return (Some(flow), parts);
        }
        (None, self.groups(prior, source, view, ranges))
    }

    fn groups(
        &self,
        old: Option<&Projection>,
        source: &str,
        view: View,
        ranges: Vec<Range<usize>>,
    ) -> Vec<Part> {
        let lazy = source.len() >= LAZY_BYTES && ranges.len() > 1;
        let same_width = old.is_some_and(|p| p.width == self.width);
        let mut top = 0.;
        let mut parts = Vec::with_capacity(ranges.len());
        for range in ranges {
            let local = view.local(&range);
            let cached = old.and_then(|p| p.reuse(source, &range, local));
            let defer = lazy
                && range.end != source.len()
                && !(self.window.top..=self.window.bottom).contains(&top);
            let rendered = self.render(&source[range.clone()], local, cached, same_width, defer);
            let height = cached
                .filter(|p| Arc::ptr_eq(&rendered, &p.rendered))
                .map_or_else(|| rendered.galley.rect.height(), |p| p.height);
            let mut part = Part {
                range,
                top,
                height,
                rendered,
            };
            if part.rendered.estimated && self.window.needs(&part.range, top, part.height) {
                self.materialize(&mut part, source);
            }
            top += part.height;
            parts.push(part);
        }
        if lazy
            && same_width
            && let Some(target) = old.and_then(|p| p.target(source))
        {
            self.balance(&mut parts, source, target);
        }
        parts
    }

    fn render(
        &self,
        slice: &str,
        local: View,
        cached: Option<&Part>,
        same_width: bool,
        defer: bool,
    ) -> Arc<Rendered> {
        match cached.map(|p| &p.rendered) {
            Some(r) if same_width && (!r.estimated || defer) => r.clone(),
            prior if defer => Arc::new(self.estimate(
                slice,
                local,
                prior.filter(|r| r.estimated).map(AsRef::as_ref),
                false,
            )),
            _ => self.measure(slice, local),
        }
    }

    fn materialize(&self, part: &mut Part, source: &str) {
        part.rendered = self.measure(&source[part.range.clone()], part.rendered.view);
        part.height = part.rendered.galley.rect.height();
    }

    fn balance(&self, parts: &mut [Part], source: &str, target: f32) {
        loop {
            extent::balance(parts, target, self.window.bottom);
            // Redistributing space can bring another estimate into view.
            // Each retry permanently measures at least one group.
            let mut changed = false;
            let mut top = 0.;
            for part in parts.iter_mut() {
                part.top = top;
                if part.rendered.estimated && self.window.needs(&part.range, top, part.height) {
                    self.materialize(part, source);
                    changed = true;
                }
                top += part.height;
            }
            if !changed {
                break;
            }
        }
    }

    fn measure(&self, text: &str, view: View) -> Arc<Rendered> {
        Arc::new(Rendered::new(text, view, self.palette, self.ui, self.width))
    }

    pub(super) fn estimate(
        &self,
        text: &str,
        view: View,
        prior: Option<&Rendered>,
        code: bool,
    ) -> Rendered {
        let mut galley = if let Some(old) = prior {
            (*old.galley).clone()
        } else {
            self.logical_rows(text, view, code)
        };
        let mut y = 0.;
        for row in &mut galley.rows {
            let wraps = (row.size.x / self.width.max(1.)).ceil().max(1.);
            y += wraps * row.height();
            row.pos.y = y - row.height();
        }
        galley.rect = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(0., y));
        Rendered {
            view,
            galley: Arc::new(galley),
            links: vec![],
            tasks: vec![],
            list_lines: vec![],
            estimated: true,
        }
    }

    fn logical_rows(&self, text: &str, view: View, code: bool) -> Galley {
        let mut galley = Galley::concat(
            Arc::new(plain(text, self.palette)),
            &[],
            self.probe.pixels_per_point,
        );
        let mut template = self.probe.rows[0].clone();
        let row = Arc::make_mut(&mut template.row);
        row.visuals = Default::default();
        let mut glyph = row.glyphs.remove(0);
        glyph.first_vertex = 0;
        glyph.uv_rect = Default::default();
        let source_height = row.height();
        let scale = self.probe.pixels_per_point;
        let mut lines = text.split('\n').peekable();
        while let Some(line) = lines.next() {
            glyph.line_height = match view {
                View::Source => source_height,
                View::Live { .. } if code => {
                    use dutchy_egui::tokens::{Leading, TextSize};
                    (TextSize::Sm.points() * Leading::Relaxed.factor() * scale).round() / scale
                }
                View::Live { .. } => extent::line_height(line, scale),
            };
            let mut placed = template.clone();
            placed.ends_with_newline = lines.peek().is_some();
            let row = Arc::make_mut(&mut placed.row);
            row.glyphs.reserve(line.len());
            row.glyphs.extend(line.chars().enumerate().map(|(i, c)| {
                glyph.chr = c;
                glyph.pos.x = i as f32 * glyph.advance_width;
                glyph
            }));
            let columns = match view {
                View::Source => row.glyphs.len(),
                View::Live { .. } if code => row.glyphs.len(),
                View::Live { .. } => extent::visible_len(line, row.glyphs.len()),
            };
            row.size = egui::vec2(glyph.advance_width * columns as f32, glyph.line_height);
            galley.rows.push(placed);
        }
        galley
    }
}

// Logical rows have no meshes. Combine bounds per group so an edit
// doesn't inspect every distant row's empty mesh and glyph geometry.
pub(super) fn join(job: super::LayoutJob, parts: &[Part], scale: f32) -> Arc<Galley> {
    let mut joined = Galley::concat(Arc::new(job), &[], scale);
    joined
        .rows
        .reserve(parts.iter().map(|p| p.rendered.galley.rows.len()).sum());
    for (i, part) in parts.iter().enumerate() {
        let child = &part.rendered.galley;
        let y = part.top;
        let delta = egui::vec2(0., y);
        joined.mesh_bounds |= child.mesh_bounds.translate(delta);
        joined.rect.max.x = joined.rect.max.x.max(child.rect.right());
        joined.rect.max.y = y + part.height;
        joined.num_indices += child.num_indices;
        joined.num_vertices += child.num_vertices;
        let start = joined.rows.len();
        joined.rows.extend_from_slice(&child.rows);
        let ratio = part.height / child.rect.height().max(1.);
        for row in &mut joined.rows[start..] {
            row.pos.y *= ratio;
            row.pos.y = ((row.pos.y + y) * scale).round() / scale;
        }
        if parts
            .get(i + 1)
            .is_some_and(|next| next.range.start > part.range.end)
            && let Some(last) = joined.rows.last_mut()
        {
            last.ends_with_newline = true;
        }
    }
    Arc::new(joined)
}
