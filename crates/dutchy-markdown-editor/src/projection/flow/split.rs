//! A newline can change Markdown interpretation arbitrarily far away.
//! For verified soft breaks, shift the parse and keep unchanged rows.
//! Other splits can still reuse estimates after a fresh parse.
use super::{Arc, CHUNK, Document, Flow, Kind, Part, Projection, View, lazy};

impl Projection {
    pub(in crate::projection) fn split_line(
        &mut self,
        layout: &lazy::Layout<'_>,
        source: &str,
        view: View,
    ) -> Option<(Option<Arc<Flow>>, Vec<Part>)> {
        let View::Live { caret } = view else {
            return None;
        };
        let old = self.flow.as_ref()?;
        let Kind::Structured(_) = old.kind else {
            return None;
        };
        let delta = source.len() as isize - self.source.len() as isize;
        if self.width != layout.width || delta.unsigned_abs() > CHUNK {
            return None;
        }
        let at = self
            .source
            .bytes()
            .zip(source.bytes())
            .take_while(|(a, b)| a == b)
            .count();
        let len = delta.max(1) as usize;
        let removed = (len as isize - delta) as usize;
        let added = source.get(at..at + len)?;
        if !added.contains('\n') || self.source.get(at + removed..)? != &source[at + len..] {
            return None;
        }
        let simple = added == "\n"
            && super::enter::word_break(&self.source, at, at + removed)
            && matches!(&old.kind,Kind::Structured(doc) if doc.simple_break(&self.source,at));
        if removed > 0 && !simple {
            return None;
        }
        let index = old.cuts.partition_point(|r| r.end < at);
        let cut = old.cuts.get(index)?;
        if at == cut.start || at + removed >= cut.end || cut.len() + len > 2 * CHUNK {
            return None;
        }
        let mut cuts = old.cuts.clone();
        cuts[index].end = cuts[index].end.checked_add_signed(delta)?;
        for r in &mut cuts[index + 1..] {
            r.start = r.start.checked_add_signed(delta)?;
            r.end = r.end.checked_add_signed(delta)?;
        }
        // A soft cut must not carry a complete line into the next slice.
        let split = old.gap(index) == 0 && index + 1 < cuts.len();
        if split {
            let lf = at + added.rfind('\n')?;
            let end = cuts[index].end;
            cuts[index].end = lf;
            cuts.insert(index + 1, lf + 1..end);
        }
        let previous = old.cuts.clone();
        let codes: Vec<_> = old.cuts.iter().map(|r| old.code(r)).collect();
        let mut stable = false;
        let doc = if simple
            && let Some(old) = self.flow.take().and_then(Arc::into_inner)
            && let Kind::Structured(mut doc) = old.kind
        {
            stable = doc.insert_break(at, removed, caret);
            doc
        } else {
            Document::parse(source, caret)
        };
        let flow = Arc::new(Flow {
            kind: Kind::Structured(doc),
            cuts,
        });
        let parts = flow
            .cuts
            .iter()
            .enumerate()
            .map(|(i, range)| {
                let j = i - usize::from(split && i > index);
                let part = &self.parts[j];
                if stable && j != index {
                    let delta = if j > index { delta } else { 0 };
                    return Part {
                        range: part.range.start.saturating_add_signed(delta)
                            ..part.range.end.saturating_add_signed(delta),
                        ..part.clone()
                    };
                }
                if j != index
                    && part.rendered.estimated
                    && part.range == previous[j]
                    && codes[j] == flow.code(range)
                {
                    Part {
                        range: range.clone(),
                        ..part.clone()
                    }
                } else {
                    flow.estimate(layout, source, view, range.clone(), None)
                }
            })
            .collect();
        let parts = flow.settle(layout, source, view, parts, None);
        Some((Some(flow), parts))
    }
}
