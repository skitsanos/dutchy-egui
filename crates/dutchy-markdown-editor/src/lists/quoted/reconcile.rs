//! Reconcile the lists on both sides of a splice independently. A surviving
//! suffix can have a different depth and starting number from the caret.
use super::{CCursorRange, Quote, byte, line_start};
use crate::lists::numbering;

pub fn renumber(old: &str, text: &mut String, mut selection: CCursorRange) -> Option<CCursorRange> {
    if !text.contains('>') && !old.contains('>') {
        return numbering::renumber(old, text, selection);
    }
    let left = old
        .bytes()
        .zip(text.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    let right = old
        .bytes()
        .rev()
        .zip(text.bytes().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let first = line_start(text, text.floor_char_boundary(left));
    let suffix = |s: &str| {
        let at = s.ceil_char_boundary(s.len() - right);
        if at == 0 || s[..at].ends_with('\n') {
            return at;
        }
        s[at..].find('\n').map_or(line_start(s, at), |n| at + n + 1)
    };
    let last = suffix(text);
    let mut changed = false;
    let mut limit = usize::MAX;
    for (start, prior) in [
        (last, suffix(old)),
        (first, line_start(old, old.floor_char_boundary(left))),
    ] {
        if start >= limit || start >= text.len() {
            continue;
        }
        let Some(q) = Quote::new(text, start) else {
            continue;
        };
        if q.range.start >= limit {
            continue;
        }
        let origin =
            if q.range.start < first && old.get(..q.range.start) == text.get(..q.range.start) {
                q.range.start
            } else {
                prior
            };
        let Some(before) = Quote::new(old, origin) else {
            continue;
        };
        if super::depth(q.prefix) != super::depth(before.prefix) {
            continue;
        }
        limit = q.range.start;
        if let Some(edit) = reconcile(text, &before, &q, selection) {
            selection = edit.apply(text);
            changed = true;
        }
    }
    changed.then_some(selection)
}

fn reconcile(
    text: &str,
    before: &Quote<'_>,
    q: &Quote<'_>,
    cursor: CCursorRange,
) -> Option<super::Edit> {
    let mut local = cursor;
    let end = q.base + text[q.range.clone()].chars().count();
    for c in [&mut local.primary, &mut local.secondary] {
        let at = byte(text, c.index.0).clamp(q.range.start, q.range.end);
        c.index.0 = q.local_index(text, at);
    }
    let mut result = q.plain.clone();
    let next = numbering::renumber(&before.plain, &mut result, local)?;
    let mut edit = q.wrap(&result, next);
    for (c, old) in [
        (&mut edit.selection.primary, cursor.primary),
        (&mut edit.selection.secondary, cursor.secondary),
    ] {
        if old.index.0 < q.base {
            *c = old;
        }
        if old.index.0 > end {
            c.index.0 = q.base + edit.replacement.chars().count() + old.index.0 - end;
        }
    }
    Some(edit)
}
