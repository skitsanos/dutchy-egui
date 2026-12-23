//! Run Enter with the complete parent subtrees that intersect the selection.
//! Descendants keep their normal parser context, including task markers,
//! continuation indentation and the numbering of nested siblings.
use super::{CCursorRange, Edit, Item, Range, Split, line_start, renumber};
use crate::lists::{byte, continuation, items, numbering, parse_items, selection};

pub(crate) fn windowed(
    text: &str,
    rows: &[Range<usize>],
    at: usize,
    end: usize,
    mut cursor: CCursorRange,
) -> Option<(Edit, Split)> {
    let first = rows.partition_point(|r| r.end <= at && r.end < text.len());
    let last = rows.partition_point(|r| r.start < end.max(at + 1));
    let range = rows.get(first)?.start..rows.get(last.checked_sub(1)?)?.end;
    if at < range.start
        || end > range.end
        || range.len() > 16 * 1024
        || text.contains("]:")
        || text[range.clone()].contains(['\t', '\r'])
        || line_start(text, range.start) != range.start
    {
        return None;
    }
    let old = &text[range.clone()];
    // A block quote, fence or table embedded in a list may change the
    // parser context at the window boundary. Keep the general path.
    if old
        .lines()
        .any(|line| line.trim_start().starts_with(['>', '`', '~', '|']))
    {
        return None;
    }
    let base = text[..range.start].chars().count();
    cursor.primary.index.0 -= base;
    cursor.secondary.index.0 -= base;
    let edit = local_edit(old, at - range.start, cursor)?;
    let mut new = old.to_owned();
    let mut selection = edit.apply(&mut new);
    if let Some(adjusted) = numbering::renumber(old, &mut new, selection) {
        selection = adjusted;
    }
    let count = items(&new)
        .iter()
        .filter(|item| item.parent.is_none())
        .count();
    if count == 0 || !new.starts_with(old.chars().next()?) {
        return None;
    }
    let added = new.len();
    let (replacement, reflow, offset) =
        if count != last - first && old.starts_with(|c: char| c.is_ascii_digit()) {
            let number = canonical_start(text, &rows[..=first])?;
            renumber(text, &rows[last..], range.end, number + count as u32, &new)?
        } else {
            (new, text.len(), range.end)
        };
    selection.primary.index.0 += base;
    selection.secondary.index.0 += base;
    let split = Split {
        start: range.start,
        at: range.start,
        removed: range.len(),
        added,
        reflow,
    };
    Some((
        Edit {
            range: range.start..offset,
            replacement,
            selection,
        },
        split,
    ))
}

pub(super) fn canonical_start(text: &str, rows: &[Range<usize>]) -> Option<u32> {
    let number = |r: &Range<usize>| Item::parse(text, r.start, r.end, 0, None)?.number();
    let base = number(rows.first()?)?;
    rows.iter()
        .enumerate()
        .all(|(i, r)| number(r) == Some(base + i as u32))
        .then_some(base + rows.len() as u32 - 1)
}

fn local_edit(text: &str, at: usize, cursor: CCursorRange) -> Option<Edit> {
    let start = line_start(text, at);
    let list = parse_items(text, text, Some(start));
    let i = list
        .iter()
        .rposition(|r| r.start <= start && start < r.end)?;
    let row = &list[i];
    if start != row.start && !continuation::is_line(text, row, start) {
        return None;
    }
    if !cursor.is_empty()
        && let Some(end) = selection::selected_end(text, &list[i..], cursor)
    {
        return Some(selection::replace(text, row, end));
    }
    let end = byte(text, cursor.as_sorted_char_range().end.0);
    if !cursor.is_empty() && (text[at..end].contains('\n') || at < row.content) {
        return None;
    }
    // Exiting an empty item may need a parent outside this window.
    if row.content == row.line_end && row.start == start {
        return None;
    }
    continuation::split(text, row, at, end, false, row.next_prefix())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{Block, Document};
    use dutchy_egui::egui::text::CCursor;

    #[test]
    fn nested_commands_match_whole_note_reconciliation() {
        let text = "# Routes\n\n1. A\n\n   8. Café\n      detail\n      - [x] Child\n   9. Lake\n      1. Leaf\n   10. Dock\n2. B\n   - [ ] Bell\n3. End";
        for (start, finish) in [
            ("afé", "afé"),
            ("tail", "tail"),
            ("ild", "ild"),
            ("afé", "ke"),
            ("tail", "ock"),
            ("ild", "ell"),
            ("afé", "2. B"),
            ("ell", "ell"),
        ] {
            let at = text.find(start).unwrap();
            let end = text.find(finish).unwrap();
            let cursor = |i| CCursor::new(text[..i].chars().count());
            let mut doc = Document::parse(text, Some(at));
            let (_, Block::List(rows)) = doc.blocks.at(at).unwrap() else {
                panic!()
            };
            let selection = CCursorRange::two(cursor(end), cursor(at));
            let mut expected = text.to_owned();
            let next = local_edit(text, at, selection)
                .unwrap()
                .apply(&mut expected);
            let next = numbering::renumber(text, &mut expected, next).unwrap_or(next);
            let (edit, split) = windowed(text, rows, at, end, selection).unwrap();
            let mut actual = text.to_owned();
            let result = edit.apply(&mut actual);
            assert_eq!(actual, expected, "{start} to {finish}");
            assert_eq!(result, next);
            let caret = Some(crate::commands::byte(&actual, next.primary.index.0));
            doc.restart_list(&actual, split.start, caret);
            doc.assert_equivalent(&Document::parse(&actual, caret));
        }
    }
}
