//! Keep list coordinates local to one quote depth. Equivalent spellings
//! share a sequence, but retain their original per-line prefixes.
pub(super) mod boundary;
mod reconcile;
use super::{CCursorRange, Edit, Event, Tag, Ui, byte, line_start};
use pulldown_cmark::Parser;
pub use reconcile::renumber;

pub(crate) fn prefix(line: &str) -> Option<&str> {
    let mut rest = line;
    loop {
        let trimmed = rest.trim_start_matches(' ');
        if rest.len() - trimmed.len() > 3 {
            break;
        }
        let Some(after) = trimmed.strip_prefix('>') else {
            break;
        };
        rest = after.strip_prefix(' ').unwrap_or(after);
    }
    (rest.len() != line.len()).then(|| &line[..line.len() - rest.len()])
}

fn in_quote(text: &str, at: usize) -> bool {
    let mut quoted = false;
    for (event, span) in Parser::new(text).into_offset_iter() {
        if span.start > at {
            break;
        }
        if span.contains(&at) {
            match event {
                Event::Start(Tag::BlockQuote(_)) => quoted = true,
                Event::Start(Tag::CodeBlock(_)) => return false,
                _ => {}
            }
        }
    }
    quoted
}

fn depth(line: &str) -> usize {
    prefix(line).unwrap_or_default().matches('>').count()
}

fn block(text: &str, mut start: usize) -> std::ops::Range<usize> {
    let level = depth(&text[start..]);
    let same = |line: &str| depth(line) == level;
    let mut end = start;
    while start > 0 {
        let prev = line_start(text, start - 1);
        if !same(&text[prev..start]) {
            break;
        }
        start = prev;
    }
    for line in text[end..]
        .split_inclusive('\n')
        .take_while(|line| same(line))
    {
        end += line.len();
    }
    let body = &text[start..end];
    let last = body
        .strip_suffix("\r\n")
        .or_else(|| body.strip_suffix('\n'))
        .unwrap_or(body);
    start..start + last.len()
}

struct Quote<'a> {
    prefix: &'a str,
    range: std::ops::Range<usize>,
    base: usize,
    plain: String,
    prefixes: Vec<&'a str>,
    blank: Vec<bool>,
}

impl<'a> Quote<'a> {
    fn new(text: &'a str, start: usize) -> Option<Self> {
        let marker = prefix(&text[start..]).unwrap_or_default();
        if !marker.is_empty() && !in_quote(text, start + marker.len() - 1) {
            return None;
        }
        Some(Self::extract(text, start))
    }

    fn extract(text: &'a str, start: usize) -> Self {
        let marker = prefix(&text[start..]).unwrap_or_default();
        let range = block(text, start);
        let mut prefixes = Vec::new();
        let mut plain = String::new();
        for line in text[range.clone()].split_inclusive('\n') {
            let tag = prefix(line).unwrap_or_default();
            prefixes.push(tag);
            plain.push_str(&line[tag.len()..]);
        }
        Self {
            prefix: marker,
            base: text[..range.start].chars().count(),
            range,
            blank: plain.split('\n').map(|l| l.trim().is_empty()).collect(),
            plain,
            prefixes,
        }
    }

    fn source_line(&self, at: usize) -> usize {
        let count = self.plain[..at].matches('\n').count();
        self.range.start
            + at
            + self.prefixes[..count]
                .iter()
                .map(|p| p.len())
                .sum::<usize>()
    }

    fn source_offset(&self, at: usize) -> usize {
        let row = self.plain[..at].matches('\n').count();
        self.source_line(at) + self.prefixes.get(row).map_or(0, |p| p.len())
    }

    fn local_index(&self, text: &str, at: usize) -> usize {
        text[self.range.start..at]
            .split_inclusive('\n')
            .zip(&self.prefixes)
            .map(|(line, p)| line.chars().count().saturating_sub(p.len()))
            .sum()
    }

    fn local(&self, text: &str, mut selection: CCursorRange) -> Option<CCursorRange> {
        for cursor in [&mut selection.primary, &mut selection.secondary] {
            let at = byte(text, cursor.index.0);
            if !(self.range.start..=self.range.end).contains(&at) {
                return None;
            }
            cursor.index.0 = self.local_index(text, at);
        }
        Some(selection)
    }

    fn wrap(&self, result: &str, mut selection: CCursorRange) -> Edit {
        let mut replacement = String::new();
        let mut pos = 0;
        let common = result
            .split('\n')
            .zip(self.plain.split('\n'))
            .take_while(|(a, b)| a == b)
            .count();
        let lines = result.matches('\n').count() + 1;
        for (i, line) in result.split('\n').enumerate() {
            if i != 0 {
                replacement.push('\n');
            }
            let row = if i < common || (i == common && lines < self.prefixes.len()) {
                Some(i)
            } else {
                self.prefixes.len().checked_sub(lines - i)
            };
            let prefix = row
                .filter(|&j| (j >= common || j == i) && (line.trim().is_empty() || !self.blank[j]))
                .and_then(|j| self.prefixes.get(j))
                .copied()
                .unwrap_or(self.prefix);
            replacement.push_str(prefix);
            let pad = prefix.ends_with('>') && line.starts_with(' ');
            if pad {
                replacement.push(' ');
            }
            let width = prefix.len() + usize::from(pad);
            replacement.push_str(line);
            for cursor in [&mut selection.primary, &mut selection.secondary] {
                if cursor.index.0 >= pos {
                    cursor.index.0 += width;
                }
            }
            pos += width + line.chars().count() + 1;
        }
        selection.primary.index.0 += self.base;
        selection.secondary.index.0 += self.base;
        Edit {
            range: self.range.clone(),
            replacement,
            selection,
        }
    }
}

pub(super) fn input(
    ui: &Ui,
    text: &str,
    selection: CCursorRange,
    start: usize,
) -> (bool, Option<Edit>) {
    let Some(quote) = Quote::new(text, start) else {
        return (false, None);
    };
    let Some(selection) = quote.local(text, selection) else {
        return (false, None);
    };
    let (lock, edit) = super::plain_input(ui, &quote.plain, selection, &mut None, quote.prefix);
    let Some(edit) = edit else {
        return (lock, None);
    };
    let mut result = quote.plain.clone();
    let selection = edit.apply(&mut result);
    (lock, Some(quote.wrap(&result, selection)))
}
