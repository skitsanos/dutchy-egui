//! Preserve the parser's context across oversized Markdown blocks.
//! Each cut is a target. At a soft cut the final, incomplete row moves
//! into the next slice without adding a source character or a hard break.
use super::{
    Arc, Document, LayoutJob, Part, Projection, Range, Rendered, View, extent, fonts, lazy, plain,
};
use crate::layout::uniform;
use pulldown_cmark::{Event, Options, Parser, Tag};

mod enter;
mod split;
mod updates;

const CHUNK: usize = 1536;

// Keep the last (possibly incomplete) row outside the passive viewport.
// An unfinished inline delimiter could acquire a closer in the unread tail,
// so only use this shortcut for unmarked text and literal fenced code.
pub(super) fn opening_prefix(sample: &str) -> Option<usize> {
    let (event, span) = Parser::new(sample).into_offset_iter().next()?;
    if span.start != 0 || span.end != sample.len() {
        return None;
    }
    match event {
        Event::Start(Tag::CodeBlock(pulldown_cmark::CodeBlockKind::Fenced(_)))
            if sample.lines().count() > 1 => {}
        Event::Start(Tag::Paragraph) if !sample.contains(['\n', '*', '_', '~', '[', '`', '<']) => {}
        _ => return None,
    }
    Some(sample.floor_char_boundary(2 * CHUNK))
}

enum Kind {
    Source,
    Prose,
    Structured(Document),
    Code(Range<usize>),
}

pub(super) struct Flow {
    kind: Kind,
    cuts: Vec<Range<usize>>,
}

impl Flow {
    pub(super) fn tasks(&self) -> &[usize] {
        match &self.kind {
            Kind::Structured(doc) => &doc.tasks,
            _ => &[],
        }
    }

    pub(super) fn list_line(&self, start: usize) -> bool {
        matches!(&self.kind,Kind::Structured(doc) if doc.list_lines.binary_search(&start).is_ok())
    }

    pub fn for_document(old: Option<&Projection>, source: &str, view: View) -> Option<Arc<Self>> {
        if source.len() < lazy::LAZY_BYTES {
            return None;
        }
        if let Some(p) = old
            && p.source == source
        {
            if p.view != view
                && let View::Live { caret } = view
                && let Some(flow) = &p.flow
                && matches!(flow.kind, Kind::Structured(_))
            {
                return Some(Self::structured(source, caret));
            }
            return p.flow.clone();
        }
        let kind = match view {
            View::Source
                if source
                    .split('\n')
                    .any(|line| line.len() >= lazy::LAZY_BYTES) =>
            {
                Kind::Source
            }
            View::Source => return None,
            View::Live { caret } => Self::classify(source, caret)?,
        };
        Some(Arc::new(Self {
            kind,
            cuts: Self::cuts(source),
        }))
    }

    pub(super) fn structured(source: &str, caret: Option<usize>) -> Arc<Self> {
        Arc::new(Self {
            kind: Kind::Structured(Document::parse(source, caret)),
            cuts: Self::cuts(source),
        })
    }

    fn cuts(source: &str) -> Vec<Range<usize>> {
        let mut cuts = Vec::new();
        let mut start = 0;
        while source.len() - start > CHUNK + CHUNK / 2 {
            let limit = source.floor_char_boundary(start + CHUNK);
            let head = &source[start..limit];
            if source[limit..].starts_with('\n') {
                cuts.push(start..limit);
                start = limit + 1;
            } else if let Some(at) = head.rfind('\n') {
                cuts.push(start..start + at);
                start += at + 1;
            } else {
                let split = head
                    .rfind(' ')
                    .filter(|i| *i > CHUNK / 2)
                    .map_or(limit, |i| start + i + 1);
                cuts.push(start..split);
                start = split;
            }
        }
        cuts.push(start..source.len());
        cuts
    }

    fn classify(source: &str, caret: Option<usize>) -> Option<Kind> {
        let options =
            Options::ENABLE_TASKLISTS | Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
        let mut events = Parser::new_ext(source, options).into_offset_iter();
        let (first, span) = events.next()?;
        if !source[..span.start].trim().is_empty() || !source[span.end..].trim().is_empty() {
            return None;
        }
        match first {
            Event::Start(Tag::CodeBlock(_)) => Some(Kind::Code(span)),
            Event::Start(Tag::Paragraph) => {
                if events.any(|(e, _)| matches!(e, Event::Code(_) | Event::Start(_))) {
                    Some(Kind::Structured(Document::parse(source, caret)))
                } else {
                    Some(Kind::Prose)
                }
            }
            _ => None,
        }
    }

    pub fn build(
        self: &Arc<Self>,
        layout: &lazy::Layout<'_>,
        old: Option<&Projection>,
        source: &str,
        view: View,
    ) -> Vec<Part> {
        let prior = old.filter(|p| p.flow.as_ref().is_some_and(|f| Arc::ptr_eq(f, self)));
        let target = old
            .filter(|p| p.width == layout.width)
            .and_then(|p| p.target(source));
        let same_width = prior.is_some_and(|p| p.width == layout.width);
        let mut parts = Vec::with_capacity(self.cuts.len());
        for (i, cut) in self.cuts.iter().enumerate() {
            let cached = prior.map(|p| &p.parts[i]);
            parts.push(match cached {
                Some(p) if same_width => p.clone(),
                _ => self.estimate(layout, source, view, cut.clone(), cached),
            });
        }
        self.settle(layout, source, view, parts, target)
    }

    fn settle(
        &self,
        layout: &lazy::Layout<'_>,
        source: &str,
        view: View,
        mut parts: Vec<Part>,
        target: Option<f32>,
    ) -> Vec<Part> {
        // A new wrap can change the next slice's starting character.
        // Settle all visible slices before redistributing estimated space.
        self.refine(layout, source, view, &mut parts);
        if let Some(height) = target {
            loop {
                extent::balance(&mut parts, height, layout.window.bottom);
                if !self.refine(layout, source, view, &mut parts) {
                    break;
                }
            }
        }
        parts
    }

    fn refine(
        &self,
        layout: &lazy::Layout<'_>,
        source: &str,
        view: View,
        parts: &mut [Part],
    ) -> bool {
        let mut changed = false;
        let mut start = 0;
        let mut top = 0.;
        for (i, part) in parts.iter_mut().enumerate() {
            if part.range.start != start {
                *part = self.estimate(layout, source, view, start..self.cuts[i].end, None);
                changed = true;
            }
            if part.rendered.estimated
                && (i + 1 == self.cuts.len() || layout.window.needs(&part.range, top, part.height))
            {
                *part = self.measure(layout, source, view, i, part.range.clone());
                changed = true;
            }
            part.top = top;
            top += part.height;
            start = part.range.end + self.gap(i);
        }
        changed
    }

    fn gap(&self, i: usize) -> usize {
        self.cuts
            .get(i + 1)
            .map_or(0, |next| next.start - self.cuts[i].end)
    }

    fn code(&self, range: &Range<usize>) -> bool {
        match &self.kind {
            Kind::Code(_) => true,
            Kind::Structured(doc) => {
                doc.code_at(range.start) && doc.code_at(range.end.saturating_sub(1))
            }
            _ => false,
        }
    }

    fn estimate(
        &self,
        layout: &lazy::Layout<'_>,
        source: &str,
        view: View,
        range: Range<usize>,
        cached: Option<&Part>,
    ) -> Part {
        let prior = cached
            .filter(|p| p.rendered.estimated && p.range == range)
            .map(|p| p.rendered.as_ref());
        let rendered =
            Arc::new(layout.estimate(&source[range.clone()], view, prior, self.code(&range)));
        Part {
            range,
            height: rendered.galley.rect.height(),
            top: 0.,
            rendered,
        }
    }

    fn job(&self, layout: &lazy::Layout<'_>, source: &str, range: Range<usize>) -> LayoutJob {
        let text = &source[range.clone()];
        let palette = layout.palette;
        let mut job = match &self.kind {
            Kind::Source => plain(text, palette),
            Kind::Prose => uniform(text, palette, 0..0),
            Kind::Structured(doc) => doc.range_job(source, range, palette, Some(layout.ui)),
            Kind::Code(span) => {
                let local = |at: usize| at.clamp(range.start, range.end) - range.start;
                uniform(text, palette, local(span.start)..local(span.end))
            }
        };
        job.wrap.max_width = layout.width;
        job
    }

    fn measure(
        &self,
        layout: &lazy::Layout<'_>,
        source: &str,
        view: View,
        i: usize,
        mut range: Range<usize>,
    ) -> Part {
        let shape = |r| fonts::layout_editable(layout.ui, self.job(layout, source, r));
        let mut galley = shape(range.clone());
        if self.gap(i) == 0 && range.end < source.len() && galley.rows.len() > 1 {
            let last = galley.rows.last().unwrap().glyphs.len();
            if last > 0
                && let Some((at, _)) = source[range.clone()].char_indices().rev().nth(last - 1)
                && at > 0
            {
                range.end = range.start + at;
                galley = shape(range.clone());
            }
        }
        let mut links = Vec::new();
        if let Kind::Structured(doc) = &self.kind {
            for (span, link) in &doc.links {
                let a = span.start.max(range.start);
                let b = span.end.min(range.end);
                if a < b {
                    links.push((a - range.start..b - range.start, link.clone()));
                }
            }
        }
        let height = galley.rect.height();
        let rendered = Arc::new(Rendered {
            estimated: false,
            view,
            galley,
            links,
            tasks: vec![],
            list_lines: vec![],
        });
        Part {
            range,
            top: 0.,
            height,
            rendered,
        }
    }
}
