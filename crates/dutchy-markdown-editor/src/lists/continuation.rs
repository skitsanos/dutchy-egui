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
    if shift && !marker && padding(&text[start..at]) < item.body_column(text) {
        return None;
    }
    let (prefix, column) = if shift {
        let width = item.body_column(text);
        (" ".repeat(width), width)
    } else {
        item.next_prefix()
    };
    let continued = format!("{}{prefix}", newline(text, item));
    // Let TextEdit insert earlier text first, even on a previously empty item.
    if events[..key]
        .iter()
        .any(|e| matches!(e, Input::Text(s) | Input::Paste(s) if !s.is_empty()))
    {
        events[key] = Input::Text(continued);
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
    let split = !shift && !marker;
    let (range, replacement) = if split && text[start..at].trim_matches([' ', '\t']).is_empty() {
        // Reuse the line at Home or on an empty continuation, avoiding a blank paragraph.
        let body = text.len() - text[start..].trim_start_matches([' ', '\t']).len();
        (start..body.max(end), prefix)
    } else if at >= item.content {
        (at..end, continued)
    } else {
        return None;
    };
    events.remove(key);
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
    padding(&text[start..]) >= item.body_column(text)
}

fn padding(line: &str) -> usize {
    let padding = line.len() - line.trim_start_matches([' ', '\t']).len();
    super::columns(&line[..padding])
}
