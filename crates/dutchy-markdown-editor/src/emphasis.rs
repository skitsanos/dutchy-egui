//! Bold, Italic and Code toggle against the parsed document. A command
//! removes whole spans, never part of a delimiter run.
use pulldown_cmark::{Event, Options, Parser, Tag};
use std::ops::Range;

struct Span {
    range: Range<usize>,
    /// Bytes of delimiter on each side.
    width: usize,
}

struct Markup {
    /// Outermost spans of the command's own kind, in document order.
    spans: Vec<Span>,
    /// Every span written with the command's delimiter character.
    family: Vec<Range<usize>>,
}

fn leading(text: &str, delimiter: u8) -> usize {
    text.bytes().take_while(|&b| b == delimiter).count()
}

fn trailing(text: &str, delimiter: u8) -> usize {
    text.bytes().rev().take_while(|&b| b == delimiter).count()
}

fn markup(text: &str, marker: &str) -> Markup {
    // The same extensions as the live view, so both read one document.
    let options =
        Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_TABLES;
    let delimiter = marker.as_bytes()[0];
    let mut found = Markup {
        spans: Vec::new(),
        family: Vec::new(),
    };
    for (event, range) in Parser::new_ext(text, options).into_offset_iter() {
        let kind = match event {
            Event::Start(Tag::Strong) => "**",
            Event::Start(Tag::Emphasis) => "*",
            Event::Code(_) => "`",
            _ => continue,
        };
        // Underscore emphasis is left as written.
        if text.as_bytes()[range.start] != delimiter {
            continue;
        }
        let outermost = found
            .spans
            .last()
            .is_none_or(|last| last.range.end <= range.start);
        if kind == marker && outermost {
            let width = if kind == "`" {
                leading(&text[range.clone()], delimiter)
            } else {
                kind.len()
            };
            found.spans.push(Span {
                range: range.clone(),
                width,
            });
        }
        found.family.push(range);
    }
    found
}

fn trimmed(text: &str, start: usize, end: usize) -> (usize, usize) {
    let selected = &text[start..end];
    let inner = selected.trim();
    if inner.is_empty() {
        return (start, end);
    }
    let start = start + selected.len() - selected.trim_start().len();
    (start, start + inner.len())
}

fn is_run(text: &str, a: usize, b: usize, delimiter: u8) -> bool {
    text.as_bytes()[a.min(b)..a.max(b)]
        .iter()
        .all(|&byte| byte == delimiter)
}

/// The selection is formatted when a span opens at its first character and
/// a span closes at its last, with nothing but delimiters in between.
fn formatted(text: &str, inside: &[Span], start: usize, end: usize, delimiter: u8) -> bool {
    match (inside.first(), inside.last()) {
        (Some(first), Some(last)) => {
            is_run(text, first.range.start, start, delimiter)
                && is_run(text, end, last.range.end, delimiter)
        }
        _ => false,
    }
}

/// Remove the delimiters of each span and move the selection with the text.
fn strip(text: &mut String, spans: &[Span], mut start: usize, mut end: usize) -> (usize, usize) {
    for span in spans.iter().rev() {
        let Range {
            start: open,
            end: close,
        } = span.range;
        for cut in [close - span.width..close, open..open + span.width] {
            start -= start.clamp(cut.start, cut.end) - cut.start;
            end -= end.clamp(cut.start, cut.end) - cut.start;
            text.replace_range(cut, "");
        }
    }
    (start, end)
}

/// `*` and `**` share one delimiter run: an odd run carries emphasis and a
/// run of two or more carries strong, so `**bold**` is not italic.
fn wrapped(text: &str, start: usize, end: usize, marker: &str) -> bool {
    let delimiter = marker.as_bytes()[0];
    let run = trailing(&text[..start], delimiter).min(leading(&text[end..], delimiter));
    if marker == "*" {
        run % 2 == 1
    } else {
        run >= marker.len()
    }
}

fn unwrap(text: &mut String, start: usize, end: usize, n: usize) -> (usize, usize) {
    text.replace_range(end..end + n, "");
    text.replace_range(start - n..start, "");
    (start - n, end - n)
}

fn wrap(text: &mut String, start: usize, end: usize, marker: &str) -> (usize, usize) {
    text.insert_str(end, marker);
    text.insert_str(start, marker);
    (start + marker.len(), end + marker.len())
}

/// Toggle `marker` over a byte range and return the payload's new range, so
/// the same command toggles the wrapper off again.
pub fn toggle(text: &mut String, start: usize, end: usize, marker: &str) -> (usize, usize) {
    let delimiter = marker.as_bytes()[0];
    let n = marker.len();
    let (start, end) = trimmed(text, start, end);
    if text[start..end].bytes().all(|b| b == delimiter) {
        // An empty pair is not emphasis yet. Read the run as written.
        let half = (end - start) / 2;
        let (start, end) = (start + half, end - half);
        return if wrapped(text, start, end, marker) {
            unwrap(text, start, end, n)
        } else {
            wrap(text, start, end, marker)
        };
    }
    let Markup { spans, family } = markup(text, marker);
    let inside: Vec<Span> = spans
        .into_iter()
        .filter(|span| span.range.start < end && start < span.range.end)
        .collect();
    if formatted(text, &inside, start, end, delimiter) {
        return strip(text, &inside, start, end);
    }
    // A pair the parser reads as plain text, such as one set across two
    // paragraphs, still comes off.
    let plain = |at: usize| !family.iter().any(|span| span.contains(&at));
    if wrapped(text, start, end, marker) && plain(start - 1) && plain(end) {
        return unwrap(text, start, end, n);
    }
    // Spans of this kind inside the selection would nest in the new one.
    // Take in a span that opens or closes at the selection's edge.
    let start = inside
        .first()
        .filter(|span| is_run(text, span.range.start, start, delimiter))
        .map_or(start, |span| start.min(span.range.start));
    let end = inside
        .last()
        .filter(|span| is_run(text, end, span.range.end, delimiter))
        .map_or(end, |span| end.max(span.range.end));
    let nested: Vec<Span> = inside
        .into_iter()
        .filter(|span| start <= span.range.start && span.range.end <= end)
        .collect();
    let (start, end) = strip(text, &nested, start, end);
    wrap(text, start, end, marker)
}
