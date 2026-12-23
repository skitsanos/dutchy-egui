//! Use the sibling index for plain ordered labels and parse the affected
//! parents for nested commands or selections. Keep mixed event batches
//! on the general command path.
mod window;
use super::{
    CCursor, CCursorRange, Edit, Item, Key, Modifiers, Ui, first_event, first_key, line_start,
};
use std::ops::Range;
pub(crate) use window::windowed;

pub(crate) fn only_enter(ui: &Ui) -> bool {
    ui.input(|input| {
        let events = &input.events;
        let Some((i, Key::Enter, Modifiers::NONE)) = first_key(events) else {
            return false;
        };
        first_event(&events[i + 1..]).is_none()
    })
}

pub(crate) struct Split {
    pub start: usize,
    pub at: usize,
    pub removed: usize,
    pub added: usize,
    pub reflow: usize,
}

pub(crate) fn ordered(text: &str, at: usize, rows: &[Range<usize>]) -> Option<(Edit, Split)> {
    let start = line_start(text, at);
    let i = rows.binary_search_by_key(&start, |r| r.start).ok()?;
    let item = |r: &Range<usize>| Item::parse(text, r.start, r.end, 0, None);
    let active = item(&rows[i])?;
    if !active.indent.is_empty()
        || active.task
        || at <= active.content
        || at > active.line_end
        || text.contains("]:")
        || text.contains(['\t', '\r'])
    {
        return None;
    }
    let label = &text[active.content..active.line_end];
    if !label.chars().all(|c| c.is_alphanumeric() || c == ' ')
        || &text[active.start + active.marker.len()..active.content] != " "
    {
        return None;
    }
    let current = window::canonical_start(text, &rows[..=i])?;
    let next = active.numbered(current + 1);
    if next.len() != active.marker.len() {
        return None;
    }
    let prefix = format!("\n{next} ");
    let selection = CCursorRange::one(CCursor::new(text[..at].chars().count() + prefix.len()));
    let (result, reflow, offset) = renumber(text, &rows[i + 1..], at, current + 2, &prefix)?;
    Some((
        Edit {
            range: at..offset,
            replacement: result,
            selection,
        },
        Split {
            start,
            at,
            removed: 0,
            added: prefix.len(),
            reflow,
        },
    ))
}

fn renumber(
    text: &str,
    rows: &[Range<usize>],
    at: usize,
    first: u32,
    prefix: &str,
) -> Option<(String, usize, usize)> {
    let mut result = String::with_capacity(rows.last().map_or(at, |r| r.end) - at + prefix.len());
    result.push_str(prefix);
    let mut offset = at;
    let mut reflow = text.len();
    for (j, span) in rows.iter().enumerate() {
        let sibling = Item::parse(text, span.start, span.end, 0, None)?;
        if sibling.start != span.start || !sibling.indent.is_empty() || sibling.number().is_none() {
            return None;
        }
        let n = first + j as u32;
        if n > 999_999_999 {
            return None;
        }
        if sibling.number() == Some(n) {
            continue;
        }
        let marker = sibling.numbered(n);
        result.push_str(&text[offset..sibling.start]);
        result.push_str(&marker);
        offset = sibling.start + sibling.marker.len();
        if marker.len() != sibling.marker.len() {
            reflow = reflow.min(sibling.start);
            let delta = marker.len() as isize - sibling.marker.len() as isize;
            let mut lines = text[offset..sibling.end].split_inclusive('\n');
            result.push_str(lines.next()?);
            for line in lines {
                let spaces = line.len() - line.trim_start_matches(' ').len();
                let padding = if spaces == 0 && line.trim().is_empty() {
                    0
                } else {
                    spaces.saturating_add_signed(delta)
                };
                result.extend(std::iter::repeat_n(' ', padding));
                result.push_str(&line[spaces..]);
            }
            offset = sibling.end;
        }
    }
    Some((result, reflow, offset))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{Block, Document};

    #[test]
    fn indexed_and_general_splits_agree_on_descendants_and_numbering() {
        for text in [
            "8. Café\n   continued\n   1. child\n9. Second\n   - [ ] Note\n10. Last",
            "97) Café\n98) Dock\n99) Third\n    child\n    1. Ferry\n       - [x] Ramp",
            "1. Café\n2. Another\n3. End\n\n# Routes\n\n42. Separate",
            "1. Café\n2. Another\n\n1. Reset\n   - [ ] Check\n2. End",
        ] {
            let mut doc = Document::parse(text, None);
            let at = text.find("Café").unwrap() + 1;
            let (_, Block::List(rows)) = doc.blocks.at(at).unwrap() else {
                panic!()
            };
            let (edit, split) = ordered(text, at, rows).unwrap();
            let mut result = text.to_owned();
            let next = edit.apply(&mut result);
            let mut expected = text.to_owned();
            expected.insert_str(at, &result[at..at + split.added]);
            let cursor = super::super::renumber(text, &mut expected, next).unwrap_or(next);
            assert_eq!(result, expected);
            assert_eq!(cursor, next);
            let caret = Some(at + split.added);
            doc.restart_list(&result, split.start, caret);
            doc.assert_equivalent(&Document::parse(&result, caret));
        }
    }

    #[test]
    fn ambiguous_labels_or_numbering_use_general_reconciliation() {
        for text in [
            "1. **Café**",
            "1. [ ] Café",
            "1. A\n5. Café",
            "9. Café\n10. Next",
            "1. Café\n\n[ref]: /route",
        ] {
            let doc = Document::parse(text, None);
            let at = text.find("Café").unwrap() + 1;
            let (_, Block::List(rows)) = doc.blocks.at(at).unwrap() else {
                panic!()
            };
            assert!(ordered(text, at, rows).is_none());
        }
    }
}
