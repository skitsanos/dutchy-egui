use super::{CCursor, CCursorRange, Edit, Input, Item, Key, continuation, indent, line_start};

fn backspace(text: &str, list: &[Item<'_>], i: usize, selection: CCursorRange) -> Option<Edit> {
    let item = &list[i];
    if item.parent.is_some() {
        return indent(text, list, i, selection, true);
    }
    Some(Edit {
        range: item.start..item.content,
        replacement: String::new(),
        selection: CCursorRange::one(CCursor::new(text[..item.start].chars().count())),
    })
}

pub(super) fn take(
    events: &mut Vec<Input>,
    text: &str,
    list: &[Item<'_>],
    i: usize,
    at: usize,
    selection: CCursorRange,
) -> Option<Edit> {
    let (index, key, modifiers) = super::first_key(events)?;
    if modifiers.any() {
        return None;
    }
    let item = &list[i];
    let edit = match key {
        Key::Backspace if at == item.content => backspace(text, list, i, selection)?,
        Key::Backspace => join_previous(text, item, at)?,
        Key::Delete => join_next(text, list, i, at)?,
        _ => return None,
    };
    events.remove(index);
    Some(edit)
}

fn join_previous(text: &str, item: &Item<'_>, at: usize) -> Option<Edit> {
    let start = line_start(text, at);
    if start == item.start || !text[start..at].bytes().all(|b| matches!(b, b' ' | b'\t')) {
        return None;
    }
    let previous = &text[..start - 1];
    let end = previous.strip_suffix('\r').unwrap_or(previous).len();
    let left = line_start(text, end);
    if left != item.start && !continuation::is_line(text, item, left) {
        return None;
    }
    join_lines(text, end, start, left)
}

fn join_next(text: &str, list: &[Item<'_>], i: usize, at: usize) -> Option<Edit> {
    let item = &list[i];
    // End may put the caret on either side of the CR in a CRLF.
    let lf = at + usize::from(text[at..].starts_with('\r'));
    if text.as_bytes().get(lf) != Some(&b'\n') {
        return None;
    }
    let end = lf - usize::from(text[..lf].ends_with('\r'));
    let start = lf + 1;
    if let Ok(index) = list.binary_search_by_key(&start, |row| row.start) {
        return Some(merge_item(text, item, &list[index], end));
    }
    if start >= item.end || !continuation::is_line(text, item, start) {
        return None;
    }
    join_lines(text, end, start, start)
}

// The adjacent line can be inside fenced or indented code, even when
// the active line belongs to a list. Leave that boundary to TextEdit.
fn join_lines(text: &str, end: usize, start: usize, neighbor: usize) -> Option<Edit> {
    if super::parse_items(text, text, Some(neighbor)).is_empty() {
        return None;
    }
    let body = text.len() - text[start..].trim_start_matches([' ', '\t']).len();
    Some(join(text, end, body))
}

fn join(text: &str, end: usize, body: usize) -> Edit {
    let has_text = body < text.len() && !text[body..].starts_with(['\r', '\n']);
    let space = has_text && !text[..end].ends_with(char::is_whitespace);
    Edit {
        range: end..body,
        replacement: if space { " ".into() } else { String::new() },
        selection: CCursorRange::one(CCursor::new(text[..end].chars().count())),
    }
}

fn merge_item(text: &str, item: &Item<'_>, next: &Item<'_>, end: usize) -> Edit {
    let mut edit = join(text, end, next.content);
    edit.rebase_tail(text, next, item.body_column(text));
    edit
}
