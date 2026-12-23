//! Align each continuation with its owner, even when a nested list or
//! block quote separates the paragraph from its marker.
use super::{Document, Range};
use crate::lists::{Item, line_start, marker_start, quote_prefix};

pub(super) fn body_start(text: &str, marker: usize) -> usize {
    let line = line_start(text, marker);
    line + quote_prefix(&text[line..marker]).map_or(0, str::len)
}

pub(super) struct Row {
    start: usize,
    end: usize,
    label: Range<usize>,
    column: usize,
}

impl Row {
    pub(super) fn parse(text: &str, span: Range<usize>) -> Option<Self> {
        let marker = marker_start(text, span.start);
        let body = body_start(text, marker);
        let local = &text[body..];
        let item = Item::parse(local, marker - body, span.end - body, 0, None)?;
        Some(Self {
            start: line_start(text, marker),
            end: span.end,
            label: body..body + item.content,
            column: item.body_column(local),
        })
    }
}

impl Document {
    pub(super) fn continuations(
        &mut self,
        text: &str,
        from: usize,
        rows: &[Row],
        code: &[Range<usize>],
    ) {
        let mut rows = rows.iter().peekable();
        let mut stack: Vec<&Row> = Vec::new();
        let mut offset = from;
        for line in text[from..].split_inclusive('\n') {
            let start = offset;
            offset += line.len();
            while stack.last().is_some_and(|row| row.end <= start) {
                stack.pop();
            }
            if let Some(row) = rows.next_if(|row| row.start == start) {
                self.list_lines.push(start);
                stack.push(row);
            } else if let Some(row) = stack.last() {
                let i = code.partition_point(|block| block.end <= start);
                if code.get(i).is_some_and(|block| block.contains(&start)) {
                    continue;
                }
                let body = line
                    .strip_prefix(&text[row.start..row.label.start])
                    .unwrap_or(line);
                if crate::lists::is_continuation(body, row.column) {
                    self.list_lines.push(start);
                }
                self.align_line(text, start, line, row);
            }
        }
    }

    fn align_line(&mut self, text: &str, start: usize, line: &str, row: &Row) {
        let prefix = &text[row.start..row.label.start];
        let Some(body) = line.strip_prefix(prefix) else {
            return;
        };
        let at = start + prefix.len();
        let padding = body
            .bytes()
            .take(row.column)
            .take_while(|&b| b == b' ')
            .count();
        if body.is_empty() || self.styles[at].code {
            return;
        }
        let align = Some((row.label.start, row.label.end));
        if padding == 0 {
            // Lazy continuations have no source space to hide. Offset
            // the first run directly so the caret still has one slot per character.
            if !body.trim().is_empty() {
                let first = self.styles[at];
                for style in &mut self.styles[at..at + body.trim_end_matches(['\r', '\n']).len()] {
                    if *style != first {
                        break;
                    }
                    style.align = align;
                }
            }
        } else {
            for style in &mut self.styles[at..at + padding] {
                style.align = align;
                style.hidden = true;
            }
        }
    }
}
