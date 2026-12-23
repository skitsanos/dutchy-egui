use super::{Arc, Flow, Kind, Part, Projection, Range, View, lazy};
use crate::{layout::Block, lists};
use dutchy_egui::egui::{self, Ui, text::CCursorRange};

impl Projection {
    // None means use the normal command path. A literal newline stays
    // with TextEdit, which owns undo grouping and cursor placement.
    pub(crate) fn enter(
        &mut self,
        ui: &Ui,
        text: &str,
        selection: CCursorRange,
    ) -> Option<Option<lists::Edit>> {
        if !lists::split::only_enter(ui) || self.source != text {
            return None;
        }
        let Kind::Structured(doc) = &self.flow.as_ref()?.kind else {
            return None;
        };
        let selected = selection.as_sorted_char_range();
        let at = crate::commands::byte(text, selected.start.0);
        let end = if selection.is_empty() {
            at
        } else {
            crate::commands::byte(text, selected.end.0)
        };
        let probe = if at == text.len() && !text.ends_with('\n') {
            at.saturating_sub(1)
        } else {
            at
        };
        if let (_, Block::List(rows)) = doc.blocks.at(probe)? {
            let (edit, split) = if selection.is_empty()
                && let Some(split) = lists::split::ordered(text, at, rows)
            {
                split
            } else {
                lists::split::windowed(text, rows, at, end, selection)?
            };
            ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
            self.restart = Some(split);
            return Some(Some(edit));
        }
        (word_break(text, at, end) && doc.simple_break(text, at)).then_some(None)
    }

    pub(in crate::projection) fn list_tail(
        &mut self,
        layout: &lazy::Layout<'_>,
        source: &str,
        view: View,
    ) -> Option<(Option<Arc<Flow>>, Vec<Part>)> {
        let split = self.restart.take()?;
        let View::Live { caret } = view else {
            return None;
        };
        if layout.width != self.width {
            return None;
        }
        let shared = self.flow.as_mut()?;
        let flow = Arc::get_mut(shared)?;
        let Kind::Structured(doc) = &mut flow.kind else {
            return None;
        };
        doc.restart_list(source, split.start, caret);
        // Release the combined row references before patching character
        // buffers held by the individual estimates.
        self.galley = self.probe.clone();
        let mut parts = std::mem::take(&mut self.parts);
        let (prefix, suffix, old_start) = flow.recut(source, &split);
        let old_caret = matches!(self.view, View::Live { caret: Some(at) } if at < split.start);
        let mut updated = Vec::with_capacity(flow.cuts.len());
        for (i, range) in flow.cuts.iter().enumerate() {
            if i < prefix && (!old_caret || parts[i].rendered.estimated) {
                updated.push(parts[i].clone());
            } else if suffix.contains(&i)
                && patch_numbers(
                    &mut parts[old_start + i - suffix.start],
                    &source[range.clone()],
                )
            {
                updated.push(Part {
                    range: range.clone(),
                    ..parts[old_start + i - suffix.start].clone()
                });
            } else {
                updated.push(flow.estimate(layout, source, view, range.clone(), None));
            }
        }
        let parts = flow.settle(layout, source, view, updated, None);
        Some((Some(shared.clone()), parts))
    }
}

impl Flow {
    // Replace every cut touched by the edit, through the next hard break.
    // Later rows stay reusable until a marker changes indentation width.
    fn recut(&mut self, source: &str, split: &lists::split::Split) -> (usize, Range<usize>, usize) {
        let first = self.cuts.partition_point(|r| r.end < split.at);
        let mut last = self
            .cuts
            .partition_point(|r| r.start < split.at + split.removed)
            .max(first + 1);
        while last < self.cuts.len() && self.gap(last - 1) == 0 {
            last += 1;
        }
        let delta = split.added as isize - split.removed as isize;
        let restart = self.cuts.partition_point(|r| r.end < split.reflow);
        let begin = self.cuts[first].start;
        if last >= restart {
            self.cuts.truncate(first);
            self.extend_range(source, begin..source.len());
            return (first, 0..0, 0);
        }
        let end = self.cuts[last - 1].end.saturating_add_signed(delta);
        let old = self.cuts.split_off(first);
        self.extend_range(source, begin..end);
        let start = self.cuts.len();
        self.cuts.extend(
            old[last - first..restart - first]
                .iter()
                .map(|r| r.start.saturating_add_signed(delta)..r.end.saturating_add_signed(delta)),
        );
        let suffix = start..self.cuts.len();
        if let Some(changed) = old.get(restart - first) {
            self.extend_range(
                source,
                changed.start.saturating_add_signed(delta)..source.len(),
            );
        }
        (first, suffix, last)
    }

    fn extend_range(&mut self, source: &str, range: Range<usize>) {
        let base = range.start;
        self.cuts.extend(
            Self::cuts(&source[range])
                .into_iter()
                .map(|r| base + r.start..base + r.end),
        );
    }
}

pub(super) fn word_break(text: &str, at: usize, end: usize) -> bool {
    text[..at].ends_with(char::is_alphabetic)
        && text[end..].starts_with(char::is_alphabetic)
        && text[at..end].chars().all(|c| c == ' ' || c.is_alphabetic())
}

// Same-width marker changes preserve the geometry of logical rows.
// Measured rows use proportional figures and always need fresh shaping.
fn patch_numbers(part: &mut Part, new: &str) -> bool {
    if !part.rendered.estimated {
        return false;
    }
    let Some(rendered) = Arc::get_mut(&mut part.rendered) else {
        return false;
    };
    let Some(galley) = Arc::get_mut(&mut rendered.galley) else {
        return false;
    };
    let old = &galley.job.text;
    if old == new {
        return true;
    }
    if old.len() != new.len()
        || !old
            .bytes()
            .zip(new.bytes())
            .all(|(a, b)| a == b || (a.is_ascii_digit() && b.is_ascii_digit()))
    {
        return false;
    }
    for ((placed, before), after) in galley
        .rows
        .iter_mut()
        .zip(old.split('\n'))
        .zip(new.split('\n'))
    {
        if before != after {
            let row = Arc::make_mut(&mut placed.row);
            for (glyph, c) in row.glyphs.iter_mut().zip(after.chars()) {
                glyph.chr = c;
            }
        }
    }
    Arc::make_mut(&mut galley.job).text.replace_range(.., new);
    true
}

#[cfg(test)]
impl Flow {
    pub(in crate::projection) fn check_document(&self, full: &super::Document) {
        let Kind::Structured(doc) = &self.kind else {
            panic!()
        };
        doc.assert_equivalent(full);
    }
}
