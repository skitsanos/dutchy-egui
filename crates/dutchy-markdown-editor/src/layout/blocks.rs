//! Top-level boundaries at which Enter can avoid rediscovering list context.
use super::{Document, Event, Range, Tag};

#[cfg_attr(test, derive(Debug, PartialEq))]
pub(crate) enum Block {
    Paragraph,
    Fence,
    Table,
    List(Vec<Range<usize>>),
}

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Default)]
pub(crate) struct Index(Vec<(Range<usize>, Block)>);

impl Index {
    pub(super) fn observe(&mut self, event: &Event<'_>, span: Range<usize>, depth: usize) {
        if depth == 2
            && matches!(event, Event::Start(Tag::Item))
            && let Some((group, Block::List(items))) = self.0.last_mut()
            && group.contains(&span.start)
        {
            items.push(span);
            return;
        }
        if depth != 1 {
            return;
        }
        let kind = match event {
            Event::Start(Tag::Paragraph) => Block::Paragraph,
            Event::Start(Tag::Table(_)) => Block::Table,
            Event::Start(Tag::CodeBlock(pulldown_cmark::CodeBlockKind::Fenced(_))) => Block::Fence,
            Event::Start(Tag::List(_)) => Block::List(vec![]),
            _ => return,
        };
        self.0.push((span, kind));
    }

    pub(crate) fn at(&self, at: usize) -> Option<(&Range<usize>, &Block)> {
        let i = self.0.partition_point(|(span, _)| span.end <= at);
        let (span, kind) = self.0.get(i)?;
        span.contains(&at).then_some((span, kind))
    }

    pub(super) fn shift(&mut self, at: usize, delta: isize) {
        let shift = |r: &mut Range<usize>| {
            if r.start > at {
                r.start = r.start.saturating_add_signed(delta);
            }
            if r.end > at {
                r.end = r.end.saturating_add_signed(delta);
            }
        };
        for (span, kind) in &mut self.0 {
            shift(span);
            if let Block::List(rows) = kind {
                for row in rows {
                    shift(row);
                }
            }
        }
    }
}

impl Document {
    // A soft break in ordinary prose preserves inline delimiter flanking.
    // In a table, splitting a row can redistribute (or discard) cells.
    // Compare the two row parses with their actual column header first.
    pub(crate) fn simple_break(&self, text: &str, at: usize) -> bool {
        let Some((span, kind)) = self.blocks.at(at) else {
            return false;
        };
        let line = crate::lists::line_start(text, at);
        match kind {
            Block::Fence => {
                line > span.start && !text[line..at].trim_start().starts_with(['`', '~'])
            }
            Block::Paragraph => {
                !text[span.clone()].contains(['[', '<', '&', '\\', '`', '_', '|', '\r'])
                    && !text[at..span.end].contains("\n=")
                    && !text[at..span.end].contains("\n-")
            }
            Block::Table => self.table_break(text, span.start, line, at),
            Block::List(_) => false,
        }
    }

    fn table_break(&self, text: &str, start: usize, line: usize, at: usize) -> bool {
        if line <= start {
            return false;
        }
        let Some((offset, _)) = text[start..line].match_indices('\n').nth(1) else {
            return false;
        };
        let header = &text[start..=start + offset];
        let row = text[line..].split('\n').next().unwrap_or_default();
        if header.len() + row.len() > 8192
            || !row.starts_with('|')
            || row.contains(['[', '<', '&', '\\', '`', '_', '\r'])
        {
            return false;
        }
        let mut sample = format!("{header}{row}");
        let split = header.len() + at - line;
        sample.insert(split, '\n');
        let doc = Self::parse(&sample, None);
        let Some((range, Block::Table)) = doc.blocks.at(split) else {
            return false;
        };
        if range.end != sample.len() {
            return false;
        }
        let old = &self.styles[line..line + row.len()];
        let local = &doc.styles[header.len()..];
        self.caret.is_none_or(|c| {
            c < line
                || c >= line + row.len()
                || !self.markers.iter().any(|(_, owner)| owner.contains(&c))
        }) && old[..at - line] == local[..at - line]
            && old[at - line..] == local[at - line + 1..]
            && !self.markers.iter().any(|(_, owner)| owner.contains(&at))
    }
}

impl Document {
    // At a top-level sibling the parser has no parent containers to
    // reconstruct. Keep the earlier siblings in the same numbering group.
    pub(crate) fn restart_list(&mut self, text: &str, from: usize, caret: Option<usize>) {
        self.move_caret(caret, &mut Vec::new());
        self.styles.truncate(from);
        self.styles.resize(text.len(), super::Style::default());
        self.markers.retain(|(_, owner)| owner.start < from);
        self.links.retain(|(span, _)| span.start < from);
        for offsets in [&mut self.bullets, &mut self.tasks, &mut self.list_lines] {
            offsets.truncate(offsets.partition_point(|&p| p < from));
        }
        let groups = &mut self.blocks.0;
        groups.truncate(groups.partition_point(|(r, _)| r.start <= from));
        let (prefix, Block::List(mut rows)) = groups.pop().unwrap() else {
            unreachable!()
        };
        rows.truncate(rows.partition_point(|r| r.start < from));
        let index = groups.len();
        self.parse_from(text, from);
        let Some((range, Block::List(tail))) = self.blocks.0.get_mut(index) else {
            *self = Self::parse(text, caret);
            return;
        };
        range.start = prefix.start;
        rows.append(tail);
        *tail = rows;
    }
}

#[cfg(test)]
impl Document {
    pub(crate) fn assert_equivalent(&self, full: &Document) {
        assert_eq!(self.blocks, full.blocks);
        assert_eq!(self.tasks, full.tasks);
        assert_eq!(self.markers, full.markers);
        assert_eq!(self.list_lines, full.list_lines);
        assert_eq!(self.bullets, full.bullets);
        assert_eq!(self.styles.len(), full.styles.len());
        assert_eq!(
            self.styles
                .iter()
                .zip(&full.styles)
                .position(|(a, b)| a != b),
            None
        );
    }
}
