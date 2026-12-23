//! Enter and Shift+Enter share the same item on marker and continuation lines.
use super::{CCursor, CCursorRange, Edit, Input, Item, Key, Modifiers, byte, line_start, newline};

fn is_enter(event: &Input) -> bool {
    matches!(event, Input::Key { key: Key::Enter, pressed: true, modifiers, .. }
        if !modifiers.any() || *modifiers == Modifiers::SHIFT)
}

pub(super) fn take(
    events: &mut Vec<Input>,
    text: &str,
    list: &[Item<'_>],
    i: usize,
    at: usize,
    selection: CCursorRange,
    quote: &str,
) -> Option<Edit> {
    let key = events.iter().position(is_enter)?;
    let shift = matches!(
        events[key],
        Input::Key {
            modifiers: Modifiers { shift: true, .. },
            ..
        }
    );
    let item = &list[i];
    // egui can place End between the two bytes of a CRLF.
    let at = if selection.is_empty() && text[..at].ends_with('\r') && text[at..].starts_with('\n') {
        at - 1
    } else {
        at
    };
    let start = line_start(text, at);
    let end = if selection.is_empty() {
        at
    } else {
        byte(text, selection.as_sorted_char_range().end.0)
    };
    let marker = start == item.start;
    // A selection across lines stays ordinary text and takes a literal newline.
    if !selection.is_empty() && (text[at..end].contains('\n') || at < item.content) {
        return None;
    }
    if shift
        && !marker
        && padding(&text[start..at]) < padding(&text[start..]).min(item.body_column(text))
    {
        return None;
    }
    let (prefix, column) = if shift {
        let width = item.body_column(text);
        (" ".repeat(width), width)
    } else {
        item.next_prefix()
    };
    // Let TextEdit insert earlier text first, even on a previously empty item.
    if events[..key]
        .iter()
        .any(|e| matches!(e, Input::Text(s) | Input::Paste(s) if !s.is_empty()))
    {
        events[key] = Input::Text(format!("{}{quote}{prefix}", newline(text, item)));
        // Keep native input ordering and adjust only the untouched lines below.
        if shift || column == item.body_column(text) || !text[end..item.end].contains('\n') {
            return None;
        }
        let mut tail = Edit {
            range: end..end,
            replacement: String::new(),
            selection,
        };
        tail.rebase_tail(text, item, column);
        return Some(tail);
    }
    if !shift && marker && item.content == item.line_end {
        events.remove(key);
        return Some(super::indentation::exit_empty(text, list, i));
    }
    let edit = split(text, item, at, end, shift, (prefix, column))?;
    events.remove(key);
    Some(edit)
}

// Both the full command path and indexed Enter use the same insertion
// and indentation rules once the owning item and range are known.
pub(super) fn split(
    text: &str,
    item: &Item<'_>,
    at: usize,
    end: usize,
    shift: bool,
    (prefix, column): (String, usize),
) -> Option<Edit> {
    let start = line_start(text, at);
    let split = !shift && start != item.start;
    let (range, replacement) = if split && text[start..at].trim_matches([' ', '\t']).is_empty() {
        // Reuse the line at Home or on an empty continuation, avoiding a blank paragraph.
        let body = text.len() - text[start..].trim_start_matches([' ', '\t']).len();
        (start..body.max(end), prefix)
    } else if at >= item.content {
        (at..end, format!("{}{prefix}", newline(text, item)))
    } else {
        return None;
    };
    let cursor = text[..range.start].chars().count() + replacement.chars().count();
    let mut edit = Edit {
        range,
        replacement,
        selection: CCursorRange::one(CCursor::new(cursor)),
    };
    if !shift {
        edit.rebase_tail(text, item, column);
    }
    Some(edit)
}

pub(super) fn is_line(text: &str, item: &Item<'_>, start: usize) -> bool {
    start < item.end && is_continuation(&text[start..item.end], item.body_column(text))
}

pub(crate) fn is_continuation(line: &str, column: usize) -> bool {
    padding(line) >= column
        || !line
            .split('\n')
            .next()
            .unwrap_or_default()
            .trim()
            .is_empty()
}

fn padding(line: &str) -> usize {
    let padding = line.len() - line.trim_start_matches([' ', '\t']).len();
    super::columns(&line[..padding])
}

// Ordinary prose need not trigger a full list parse. A lazy continuation
// can follow either a marker or an indented paragraph within an item.
pub(super) fn candidate(text: &str, start: usize) -> bool {
    let possible = |line: &str| {
        line.starts_with([' ', '\t', '-', '+', '*'])
            || line.starts_with(|c: char| c.is_ascii_digit())
    };
    possible(&text[start..])
        || text[..start]
            .lines()
            .rev()
            .take_while(|line| !line.trim().is_empty())
            .any(possible)
}
