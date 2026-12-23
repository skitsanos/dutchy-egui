use super::{CCursor, CCursorRange, Edit, Input, Item, Key, Modifiers, line_start, newline};

// A selection within a single item is ordinary text, even when it spans
// several continuation lines. The far endpoint is exclusive.
pub(super) fn take(
    events: &mut Vec<Input>,
    text: &str,
    list: &[Item<'_>],
    first: usize,
    selection: CCursorRange,
) -> Option<Edit> {
    let (index, key @ (Key::Enter | Key::Backspace | Key::Delete), modifiers) =
        super::first_key(events)?
    else {
        return None;
    };
    let shift_enter = key == Key::Enter && modifiers == Modifiers::SHIFT;
    if modifiers.any() && !shift_enter {
        return None;
    }
    let item = &list[first];
    let end = selected_end(text, &list[first..], selection)?;
    events.remove(index);
    if shift_enter {
        // Consume the shortcut even without a predecessor. A literal
        // newline would otherwise delete only part of the selection.
        return continue_previous(text, list, first, end);
    }
    Some(if key == Key::Enter {
        replace(text, item, end)
    } else {
        remove(text, list, item.start, end)
    })
}

pub(super) fn continue_previous(
    text: &str,
    list: &[Item<'_>],
    first: usize,
    end: usize,
) -> Option<Edit> {
    let item = &list[first];
    let sibling = list[..first]
        .iter()
        .rposition(|row| row.parent == item.parent && row.end == item.start);
    // Keep an existing sibling's children below its new continuation.
    // For the first child, continue the parent at the selection itself.
    let (owner, before) = match sibling {
        Some(i) => (&list[i], list[i + 1].start),
        None => (&list[item.parent?], item.start),
    };
    let start = text[..before].trim_end_matches(['\r', '\n']).len();
    let tail = text[..item.start].trim_end_matches(['\r', '\n']).len();
    let mut replacement = format!(
        "{}{}",
        newline(text, owner),
        " ".repeat(owner.body_column(text))
    );
    let cursor = text[..start].chars().count() + replacement.len();
    replacement.push_str(&text[start..tail]);
    let end = text[..end].trim_end_matches(['\r', '\n']).len();
    Some(Edit {
        range: start..end,
        replacement,
        selection: CCursorRange::one(CCursor::new(cursor)),
    })
}

pub(super) fn replace(text: &str, item: &Item<'_>, end: usize) -> Edit {
    // Keep the terminator and any blank separator following the last subtree.
    let end = text[..end].trim_end_matches(['\r', '\n']).len();
    let replacement = item.prefix(item.marker);
    let cursor = text[..item.start].chars().count() + replacement.chars().count();
    Edit {
        range: item.start..end,
        replacement,
        selection: CCursorRange::one(CCursor::new(cursor)),
    }
}

pub(super) fn remove(text: &str, list: &[Item<'_>], mut start: usize, mut end: usize) -> Edit {
    let mut cursor = text[..start].chars().count();
    if let Ok(next) = list.binary_search_by_key(&end, |item| item.start) {
        cursor += text[end..list[next].content].chars().count();
    } else if end == text.len() && !text.ends_with('\n') {
        start = text[..start].trim_end_matches(['\r', '\n']).len();
        cursor = text[..start].chars().count();
    } else if start > 0 && end < text.len() && text[..end].ends_with('\n') {
        // Markdown includes trailing blank lines in the last item's span.
        // Keep a separator before prose unless one already precedes the cut.
        let separator = line_start(text, end - 1);
        let previous = line_start(text, start - 1);
        if text[separator..end].trim().is_empty() && !text[previous..start].trim().is_empty() {
            end = separator;
        }
    }
    Edit {
        range: start..end,
        replacement: String::new(),
        selection: CCursorRange::one(CCursor::new(cursor)),
    }
}

// Expand through descendants once, stopping at gaps outside the list.
pub(super) fn selected_end(
    text: &str,
    list: &[Item<'_>],
    selection: CCursorRange,
) -> Option<usize> {
    let last = super::byte(text, selection.as_sorted_char_range().end.0);
    if list.get(1)?.start >= last {
        return None;
    }
    subtree_end(text, list, last)
}

pub(super) fn subtree_end(text: &str, list: &[Item<'_>], last: usize) -> Option<usize> {
    let mut end = list[0].start;
    let mut final_item = &list[0];
    for item in list.iter().take_while(|item| item.start < last) {
        if item.start > end {
            return None;
        }
        end = end.max(item.end);
        final_item = item;
    }
    if end < last {
        return None;
    }
    let final_line = line_start(text, last - usize::from(text[..last].ends_with('\n')));
    if final_line != final_item.start && super::parse_items(text, text, Some(final_line)).is_empty()
    {
        return None;
    }
    Some(end)
}
