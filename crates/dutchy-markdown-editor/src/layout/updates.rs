//! An oversized note keeps its parse while the caret moves. Only the
//! delimiters whose owner gained or lost the caret change visibility.
use super::{Document, Range};

impl Document {
    pub(crate) fn move_caret(&mut self, caret: Option<usize>, dirty: &mut Vec<Range<usize>>) {
        let previous = self.caret;
        if previous == caret {
            return;
        }
        self.caret = caret;
        for (marker, owner) in &self.markers {
            let inside = |at: usize| owner.contains(&at);
            let visible = caret.is_some_and(inside);
            if previous.is_some_and(inside) != visible {
                for style in &mut self.styles[marker.clone()] {
                    style.hidden = !visible;
                }
                dirty.push(marker.clone());
            }
        }
        for at in [previous, caret].into_iter().flatten() {
            if self.bullets.binary_search(&at).is_ok() {
                self.styles[at].bullet = caret != Some(at);
                dirty.push(at..at + 1);
            }
        }
    }

    // Only extend or shorten a word after a surviving letter. Never
    // change delimiter flanking, a marker, HTML, an entity or a link.
    pub(crate) fn replace_word(
        &mut self,
        old: &str,
        new: &str,
        removed: Range<usize>,
        inserted: Range<usize>,
    ) -> Option<()> {
        let at = removed.start;
        let (before, c) = old[..at].char_indices().next_back()?;
        let letters = |word: &str| word.chars().all(char::is_alphabetic);
        let style = self.styles[before];
        if !c.is_alphabetic()
            || !letters(&old[removed.clone()])
            || !letters(&new[inserted.clone()])
            || style.hidden
            || style.task
            || style.link
            || style.marker
            || old.contains("]:")
            || old.contains(['<', '&'])
            || self.links.iter().any(|(span, _)| span.contains(&before))
        {
            return None;
        }
        let delta = inserted.len() as isize - removed.len() as isize;
        if self.caret.is_some_and(|c| removed.contains(&c)) {
            self.caret = Some(at);
        }
        self.styles
            .splice(removed, std::iter::repeat_n(style, inserted.len()));
        if delta != 0 {
            self.shift(at, delta);
        }
        Some(())
    }

    pub(crate) fn insert_break(&mut self, at: usize, removed: usize, caret: Option<usize>) -> bool {
        let style = self.styles[at];
        self.styles.splice(at..at + removed, [style]);
        self.shift(at, 1 - removed as isize);
        let mut dirty = Vec::new();
        self.move_caret(caret, &mut dirty);
        dirty.is_empty()
    }

    fn shift(&mut self, at: usize, delta: isize) {
        self.blocks.shift(at, delta);
        let shift = |pos: &mut usize| {
            if *pos > at {
                *pos = pos.saturating_add_signed(delta);
            }
        };
        for offsets in [&mut self.tasks, &mut self.bullets, &mut self.list_lines] {
            let first = offsets.partition_point(|&pos| pos <= at);
            for offset in &mut offsets[first..] {
                shift(offset);
            }
        }
        for (marker, owner) in &mut self.markers {
            shift(&mut marker.start);
            shift(&mut marker.end);
            shift(&mut owner.start);
            shift(&mut owner.end);
        }
        for (span, _) in &mut self.links {
            shift(&mut span.start);
            shift(&mut span.end);
        }
        if !self.list_lines.is_empty() {
            for style in &mut self.styles[at..] {
                if let Some((from, to)) = &mut style.align {
                    shift(from);
                    shift(to);
                }
            }
        }
        if let Some(caret) = &mut self.caret {
            shift(caret);
        }
    }
}
