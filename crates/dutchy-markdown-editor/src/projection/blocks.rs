//! Boundaries are between complete top-level Markdown blocks. Never split
//! a list, table, block quote or code fence at an interior blank line.
use crate::lists::Syntax;
use pulldown_cmark::{Event, Options};
use std::ops::Range;

const TARGET: usize = 2048;

// Keep the opening group large enough to fill the first screen. Once
// indexed, a distant jump should only shape a few nearby blocks.
fn target(start: usize, len: usize) -> usize {
    if start > 0 && len >= super::lazy::LAZY_BYTES {
        512
    } else {
        TARGET
    }
}

pub(super) fn ranges(text: &str, live: bool) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut start = 0;
    if text.len() > TARGET && !live {
        for (at, _) in text.match_indices('\n') {
            if at - start >= target(start, text.len()) && at + 1 < text.len() {
                ranges.push(start..at);
                start = at + 1;
            }
        }
    } else if text.len() > TARGET && !text.contains("]:") {
        // Reference definitions can affect any other block in the document.
        let mut depth = 0usize;
        for (event, span) in Syntax::new(text).events(
            Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_TABLES,
        ) {
            match event {
                // One oversized group selects the shared document parse.
                // Its remaining block boundaries will not be used.
                Event::Start(_) if depth == 0 && span.len() >= super::lazy::LAZY_BYTES => break,
                Event::Start(_) => {
                    if depth == 0
                        && span.start >= start + target(start, text.len())
                        && let Some(boundary) = separator(&text[..span.start])
                    {
                        // Galley::concat supplies the newline between fragments.
                        ranges.push(start..boundary);
                        start = boundary + 1;
                    }
                    depth += 1;
                }
                Event::End(_) => depth -= 1,
                _ => {}
            }
        }
    }
    ranges.push(start..text.len());
    ranges
}

fn separator(before: &str) -> Option<usize> {
    if before.ends_with("\n\n") {
        Some(before.len() - 2)
    } else if before.ends_with("\r\n\r\n") {
        Some(before.len() - 3)
    } else {
        None
    }
}

// Most typing only changes the contents of an existing line. Limit this
// shortcut to edits after ordinary text, away from possible block openers,
// reference definitions and HTML. Anything ambiguous gets a new block index.
pub(crate) fn inline_change(old: &str, new: &str) -> Option<usize> {
    inline_ranges(old, new).map(|(range, _)| range.start)
}

pub(super) fn inline_ranges(old: &str, new: &str) -> Option<(Range<usize>, Range<usize>)> {
    let common = old
        .bytes()
        .zip(new.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    let mut at = common;
    while !old.is_char_boundary(at) || !new.is_char_boundary(at) {
        at -= 1;
    }
    let head = old[..at].rsplit('\n').next()?;
    if head.contains(['<', '>', '`', '~', '[', ']']) || !head.chars().any(char::is_alphabetic) {
        return None;
    }
    let mut tail = old[at..]
        .bytes()
        .rev()
        .zip(new[at..].bytes().rev())
        .take_while(|(a, b)| a == b)
        .count();
    while !old.is_char_boundary(old.len() - tail) || !new.is_char_boundary(new.len() - tail) {
        tail -= 1;
    }
    let ordinary = |s: &str| s.chars().all(|c| c.is_alphanumeric() || c == ' ');
    let removed = at..old.len() - tail;
    let inserted = at..new.len() - tail;
    (ordinary(&old[removed.clone()]) && ordinary(&new[inserted.clone()]))
        .then_some((removed, inserted))
}
