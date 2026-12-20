//! Swap a contiguous run of siblings with one neighbor. Descendants stay
//! inside their owner's source span, regardless of the selection endpoints.
use super::{CCursorRange, Edit, Item, Shifted, byte};

pub(super) fn reorder(
    text: &str,
    list: &[Item<'_>],
    first: usize,
    selection: CCursorRange,
    down: bool,
) -> Option<Edit> {
    let item = &list[first];
    let siblings: Vec<_> = list.iter().filter(|row| row.group == item.group).collect();
    let from = siblings.partition_point(|row| row.start < item.start);
    let last = byte(text, selection.as_sorted_char_range().end.0);
    let to = siblings
        .partition_point(|row| row.start < last)
        .max(from + 1);
    if siblings[to - 1].end < last {
        return None;
    }
    let neighbor = if down { to } else { from.checked_sub(1)? };
    let other = *siblings.get(neighbor)?;
    let affected = &siblings[from.min(neighbor)..to.max(neighbor + 1)];
    if affected.windows(2).any(|pair| pair[0].end != pair[1].start) {
        return None;
    }

    let start = affected.first()?.start;
    let end = affected.last()?.end;
    let base = siblings[0].number();
    let origin = text[..item.start].chars().count();
    let position = if down { from + 1 } else { neighbor };
    let mut moved = render(text, &siblings[from..to], base, position, selection, origin);
    let adjacent = render(
        text,
        &[other],
        base,
        if down { from } else { to - 1 },
        CCursorRange::default(),
        0,
    );

    // Keep blank separators and the final newline at their original
    // positions, even when the last row has no terminator.
    let middle = if down { other.start } else { item.start };
    let between = separator(&text[start..middle]);
    let trailing = separator(&text[middle..end]);
    let (left, right) = if down {
        (&adjacent.result, &moved.result)
    } else {
        (&moved.result, &adjacent.result)
    };
    let destination = text[..start].chars().count()
        + if down {
            left.chars().count() + between.len()
        } else {
            0
        };
    let length = moved.result.chars().count() + if down { trailing.len() } else { between.len() };
    for c in [&mut moved.cursor.primary, &mut moved.cursor.secondary] {
        c.index.0 = destination + c.index.0.saturating_sub(origin).min(length);
    }
    Some(Edit {
        range: start..end,
        replacement: format!("{left}{between}{right}{trailing}"),
        selection: moved.cursor,
    })
}

fn render(
    text: &str,
    rows: &[&Item<'_>],
    base: Option<u32>,
    position: usize,
    cursor: CCursorRange,
    pos: usize,
) -> Shifted {
    let mut out = Shifted {
        result: String::new(),
        cursor,
        pos,
    };
    for (index, row) in rows.iter().enumerate() {
        if let Some(n) = base {
            let marker = row.numbered(n + (position + index) as u32);
            out.append(text, row, row.indent, &marker);
        } else {
            out.line(&text[row.start..row.end], 0, "");
        }
    }
    out.result
        .truncate(out.result.len() - separator(&out.result).len());
    out
}

fn separator(block: &str) -> &str {
    &block[block.trim_end_matches(['\r', '\n']).len()..]
}
