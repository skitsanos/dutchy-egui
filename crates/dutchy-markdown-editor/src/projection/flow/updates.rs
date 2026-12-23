use super::{Arc, CHUNK, Flow, Kind, Part, Projection, View, lazy};
use crate::projection::blocks;

impl Projection {
    // Update the uniquely held parse in place. Keep the old parts intact
    // for the final layout comparison, including the no-op caret path.
    pub(in crate::projection) fn refresh(
        &mut self,
        layout: &lazy::Layout<'_>,
        source: &str,
        view: View,
    ) -> Option<(Option<Arc<Flow>>, Vec<Part>)> {
        let View::Live { caret } = view else {
            return None;
        };
        if layout.width != self.width
            || source.len() < lazy::LAZY_BYTES
            || (view == self.view && source == self.source)
        {
            return None;
        }
        let held = self.flow.as_mut()?;
        let flow = Arc::get_mut(held)?;
        let Kind::Structured(doc) = &mut flow.kind else {
            return None;
        };
        let mut dirty = Vec::new();
        let mut parts = self.parts.clone();
        let mut target = Some(self.galley.rect.height());
        if source != self.source {
            let (removed, inserted) = blocks::inline_ranges(&self.source, source)?;
            let at = removed.start;
            let i = parts.partition_point(|p| p.range.end < at);
            let cut = flow.cuts.get(i)?;
            let delta = inserted.len() as isize - removed.len() as isize;
            // Keep stable cut identities. Reindex past a boundary or
            // when repeated edits would make a slice unbounded.
            if at <= cut.start
                || removed.end > parts[i].range.end
                || (removed.end == parts[i].range.end && removed.end != self.source.len())
                || cut.len().saturating_add_signed(delta) > 2 * CHUNK
            {
                return None;
            }
            doc.replace_word(&self.source, source, removed, inserted)?;
            for range in flow.cuts[i..]
                .iter_mut()
                .chain(parts[i..].iter_mut().map(|p| &mut p.range))
            {
                if range.start > at {
                    range.start = range.start.saturating_add_signed(delta);
                }
                range.end = range.end.saturating_add_signed(delta);
            }
            // The surviving letter also identifies the slice on deletion at EOF.
            dirty.push(at - 1..at);
            target = None;
        }
        doc.move_caret(caret, &mut dirty);
        for span in dirty {
            let i = parts.partition_point(|p| p.range.end <= span.start);
            for (j, p) in parts
                .iter_mut()
                .enumerate()
                .skip(i)
                .take_while(|(_, p)| p.range.start < span.end)
            {
                *p = flow.estimate(layout, source, view, p.range.start..flow.cuts[j].end, None);
            }
        }
        let parts = flow.settle(layout, source, view, parts, target);
        Some((Some(held.clone()), parts))
    }
}
