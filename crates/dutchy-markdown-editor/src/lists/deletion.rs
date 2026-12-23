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
        Key::Backspace => join_previous(text, list, i, at)?,
        Key::Delete => join_next(text, list, i, at)?,
        _ => return None,
    };
    events.remove(index);
    Some(edit)
}

fn join_previous(text: &str, list: &[Item<'_>], i: usize, at: usize) -> Option<Edit> {
    let item = &list[i];
    let start = line_start(text, at);
    if start == item.start || !text[start..at].bytes().all(|b| matches!(b, b' ' | b'\t')) {
        return None;
    }
    let mut previous = start;
    loop {
        let line = &text[..previous - 1];
        let end = line.strip_suffix('\r').unwrap_or(line).len();
        let left = line_start(text, end);
        if left == item.start
            || !text[left..end].trim().is_empty()
            || continuation::is_line(text, item, left)
        {
            // A parent paragraph after a nested list must not join its child.
            if list[i + 1..]
                .iter()
                .any(|row| row.start <= left && left < row.end)
            {
                return Some(Edit {
                    range: at..at,
                    replacement: String::new(),
                    selection: CCursorRange::one(CCursor::new(text[..at].chars().count())),
                });
            }
            return join_lines(text, end, start, left);
        }
        previous = left;
    }
}

fn join_next(text: &str, list: &[Item<'_>], i: usize, at: usize) -> Option<Edit> {
    let item = &list[i];
    // End may put the caret on either side of the CR in a CRLF.
    let lf = at + usize::from(text[at..].starts_with('\r'));
    if text.as_bytes().get(lf) != Some(&b'\n') {
        return None;
    }
    let end = lf - usize::from(text[..lf].ends_with('\r'));
    let mut start = lf + 1;
    // Ignore blank paragraph separators only inside this item.
    while start < item.end && !continuation::is_line(text, item, start) {
        start += text[start..item.end].find('\n')? + 1;
    }
    if start != lf + 1 && (start >= item.end || list.iter().any(|row| row.start == start)) {
        return None;
    }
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
