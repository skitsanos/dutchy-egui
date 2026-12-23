//! A moved item joins the list at its new level: it takes that list's marker
//! type and delimiter, so the move never splits the list it lands in.
use super::{CCursorRange, Edit, Item, Shifted, byte, columns, indent_prefix};

fn same_sequence(a: &Item<'_>, b: &Item<'_>) -> bool {
    a.marker.as_bytes().last() == b.marker.as_bytes().last()
}

struct Target<'a> {
    indent: String,
    /// A neighbor already at the new level. None starts a new sublist.
    join: Option<&'a Item<'a>>,
    number: u32,
}

impl<'a> Target<'a> {
    fn after(indent: String, join: Option<&'a Item<'a>>) -> Self {
        Self {
            indent,
            join,
            number: join.and_then(Item::number).unwrap_or(0) + 1,
        }
    }

    fn marker(&self, item: &Item<'_>) -> String {
        let style = self.join.unwrap_or(item);
        if style.number().is_some() {
            style.numbered(self.number)
        } else {
            style.marker.to_owned()
        }
    }

    fn advance(&mut self, item: &Item<'_>, next: &Item<'_>) {
        if self.join.is_some() || same_sequence(item, next) {
            self.number += 1;
        } else {
            self.number = 1;
        }
    }
}

fn destination<'a>(
    text: &str,
    list: &'a [Item<'a>],
    i: usize,
    first: usize,
    out: bool,
) -> Option<Target<'a>> {
    let item = &list[i];
    if out {
        let parent = &list[item.parent?];
        return Some(Target::after(parent.indent.to_owned(), Some(parent)));
    }
    let prev = list[..first]
        .iter()
        .rposition(|other| other.parent == item.parent)?;
    let parent = &list[prev];
    if !text.get(parent.end..item.start)?.trim().is_empty() {
        return None;
    }
    // Earlier selected children are moving one level deeper. Only
    // unselected children can set the destination indent and marker.
    let last = list[prev + 1..first]
        .iter()
        .rev()
        .find(|child| child.parent == Some(prev));
    let indent = last.map_or_else(
        || " ".repeat(parent.body_column(text)),
        |child| child.indent.to_owned(),
    );
    Some(Target::after(indent, last))
}

fn shift_lines(shifted: &mut Shifted, block: &str, from: usize, to: usize) {
    for line in block.split_inclusive('\n') {
        let (bytes, width) = indent_prefix(line, from);
        if width < from {
            shifted.line(line, 0, "");
        } else {
            shifted.line(line, bytes, &" ".repeat(width - from + to));
        }
    }
}

// Siblings left behind by a promotion become children of the promoted
// item. A wider marker moves its body past them, so move them along and
// number them from the start of their old list, as the numbering pass
// does when the body stays put.
fn follow(shifted: &mut Shifted, text: &str, list: &[Item<'_>], i: usize, body: usize) -> usize {
    let item = &list[i];
    let from = columns(item.indent);
    let Some(parent) = item.parent.filter(|_| body > from) else {
        return item.end;
    };
    let mut number = list
        .iter()
        .find(|row| row.group == item.group)
        .and_then(Item::number);
    let mut at = item.end;
    for row in list[i + 1..].iter().filter(|row| row.parent == item.parent) {
        shift_lines(shifted, &text[at..row.start], from, body);
        let counted = number.filter(|_| row.group == item.group && row.number().is_some());
        let marker = counted.map_or_else(|| row.marker.to_owned(), |n| row.numbered(n));
        number = counted.map(|n| n + 1).or(number);
        let indent = " ".repeat(body + columns(row.indent).saturating_sub(from));
        shifted.append(text, row, &indent, &marker);
        at = row.end;
    }
    // Never cut back into text that has already been written out.
    let end = list[parent].end.max(at);
    shift_lines(shifted, &text[at..end], from, body);
    end
}

// Empty Enter takes the parent's prefix (including a fresh task box).
// Its remaining siblings follow the same rules as Shift+Tab.
pub(super) fn exit_empty(text: &str, list: &[Item<'_>], i: usize) -> Edit {
    let item = &list[i];
    let (replacement, body) = item
        .parent
        .map(|p| list[p].next_prefix())
        .unwrap_or_default();
    let pos = text[..item.start].chars().count() + replacement.chars().count();
    let mut edit = Edit {
        range: item.start..item.line_end,
        replacement,
        selection: CCursorRange::one(super::CCursor::new(pos)),
    };
    if body > columns(item.indent) {
        edit.rebase_tail(text, item, body);
        let mut shifted = Shifted {
            result: edit.replacement,
            cursor: edit.selection,
            pos,
        };
        shifted.result.push_str(&text[edit.range.end..item.end]);
        edit.range.end = follow(&mut shifted, text, list, i, body);
        edit.replacement = shifted.result;
    }
    // CommonMark ends an empty item before a blank separator. Keep the
    // first child directly below its new parent, preserving later gaps.
    if item.parent.is_some()
        && let Some(next) = list.get(i + 1)
        && next.parent == item.parent
        && text[item.line_end..next.start].trim().is_empty()
        && text[item.line_end..next.start].matches('\n').count() > 1
    {
        let eol = super::newline(text, item);
        if edit.range.end <= next.start {
            edit.range.end = next.start;
            edit.replacement.push_str(eol);
        } else {
            let first = edit.replacement.find('\n').unwrap() + 1;
            let rest = &edit.replacement[first..];
            let skip: usize = rest
                .split_inclusive('\n')
                .take_while(|line| line.trim().is_empty())
                .map(str::len)
                .sum();
            edit.replacement.replace_range(first..first + skip, "");
        }
    }
    edit
}

pub(super) fn indent(
    text: &str,
    list: &[Item<'_>],
    first: usize,
    selection: CCursorRange,
    out: bool,
) -> Option<Edit> {
    let start = list[first].start;
    let last = byte(text, selection.as_sorted_char_range().end.0);
    let mut shifted = Shifted {
        result: String::new(),
        cursor: selection,
        pos: text[..start].chars().count(),
    };
    let mut target = destination(text, list, first, first, out)?;
    let mut i = first;
    loop {
        let item = &list[i];
        let marker = target.marker(item);
        shifted.append(text, item, &target.indent, &marker);
        if item.end >= last {
            let body = item.body_after(text, columns(&target.indent) + marker.len());
            let end = if out {
                follow(&mut shifted, text, list, i, body)
            } else {
                item.end
            };
            return Some(Edit {
                range: start..end,
                replacement: shifted.result,
                selection: shifted.cursor,
            });
        }
        // The entire subtree moved with its root. Continue at the next
        // sibling or step back up to an enclosing list.
        i += list[i..].partition_point(|row| row.start < item.end);
        let next = list.get(i)?;
        if next.start != item.end {
            return None;
        }
        if next.parent != item.parent {
            target = destination(text, list, i, first, out)?;
        } else {
            target.advance(item, next);
        }
    }
}
