//! Commands spanning independent quote depths operate on complete subtrees.
//! No list parent is inferred across a change in quoting.
use super::{Quote, depth, prefix};
use crate::lists::{
    CCursor, CCursorRange, Cut, Edit, Input, Key, Modifiers, Ui, byte, clipboard, continuation,
    first_event, indent, line_start, parse_items, selection,
};
use std::ops::Range;

struct Section<'a> {
    quote: Quote<'a>,
    first: usize,
    end: usize,
    count: usize,
    bounds: Range<usize>,
    next_label: usize,
}

impl<'a> Section<'a> {
    fn eol(&self, text: &str) -> &'static str {
        let start = self.bounds.start;
        if text[start..]
            .split_inclusive('\n')
            .next()
            .is_some_and(|l| l.ends_with("\r\n"))
            || text[..start].ends_with("\r\n")
        {
            "\r\n"
        } else {
            "\n"
        }
    }

    fn new(text: &'a str, at: usize, last: usize) -> Option<Self> {
        let start = line_start(text, at);
        let quote = Quote::new(text, start)?;
        let plain = &quote.plain;
        let line = byte(plain, quote.local_index(text, start));
        let list = parse_items(plain, plain, Some(line));
        let first = list.iter().rposition(|r| r.start <= line && line < r.end)?;
        let row = &list[first];
        if row.start != line && !continuation::is_line(plain, row, line) {
            return None;
        }
        let stop = byte(plain, quote.local_index(text, last.min(quote.range.end)));
        let end = selection::subtree_end(plain, &list[first..], stop.max(row.start + 1))?;
        let count = list[first..].iter().take_while(|r| r.start < stop).count();
        let tail = plain[..end].trim_end_matches(['\r', '\n']).len();
        let bounds = quote.source_line(row.start)..quote.source_offset(tail);
        let next_label = list.iter().find(|r| r.start == end).map_or(0, |r| {
            quote.source_offset(r.content) - quote.source_line(end)
        });
        Some(Self {
            quote,
            first,
            end,
            count,
            bounds,
            next_label,
        })
    }
}

fn sections(text: &str, mut at: usize, last: usize) -> Option<Vec<Section<'_>>> {
    let mut parts = Vec::new();
    loop {
        let part = Section::new(text, at, last)?;
        let end = part.quote.range.end;
        parts.push(part);
        if last <= end {
            break;
        }
        at = end + text[end..].find('\n')? + 1;
        while at < last {
            let line = text[at..].split_inclusive('\n').next()?;
            if !line.trim().is_empty() {
                break;
            }
            at += line.len();
        }
        if at >= last {
            break;
        }
    }
    Some(parts)
}

fn splice(text: &str, range: Range<usize>, replacement: String) -> Edit {
    let index = text[..range.start].chars().count() + replacement.chars().count();
    Edit {
        range,
        replacement,
        selection: CCursorRange::one(CCursor::new(index)),
    }
}

fn removal(text: &str, mut range: Range<usize>, next_label: usize) -> Edit {
    if let Some(n) = text[range.end..].find('\n') {
        range.end += n + 1;
    } else {
        range.start = text[..range.start].trim_end_matches(['\r', '\n']).len();
    }
    let mut edit = splice(text, range, String::new());
    if edit.range.end < text.len() && text[..edit.range.end].ends_with('\n') {
        edit.selection =
            CCursorRange::one(CCursor::new(edit.selection.primary.index.0 + next_label));
    }
    edit
}

fn selected(
    text: &str,
    parts: &[Section<'_>],
    cursor: CCursorRange,
    event: &Input,
    cut: &mut Option<Cut>,
    ui: &Ui,
) -> Option<Edit> {
    let part = &parts[0];
    let q = &part.quote;
    let list = crate::lists::items(&q.plain);
    let first = &list[part.first];
    let last = parts.last()?;
    let range = part.bounds.start..last.bounds.end;
    let eol = part.eol(text);
    match event {
        Input::Copy | Input::Cut => {
            let block = &text[range.clone()];
            ui.ctx().copy_text(block.to_owned());
            if matches!(event, Input::Copy) {
                return None;
            }
            let edit = removal(text, range.clone(), last.next_label);
            *cut = Some(Cut::new(text, &edit, range.start, block, eol));
            Some(edit)
        }
        Input::Key {
            key: Key::Backspace | Key::Delete,
            ..
        } => Some(removal(text, range, last.next_label)),
        Input::Key {
            key: Key::Enter,
            modifiers,
            ..
        } if !modifiers.shift => {
            let tag = prefix(&text[range.start..]).unwrap_or_default();
            Some(splice(
                text,
                range,
                format!("{tag}{}", first.prefix(first.marker)),
            ))
        }
        Input::Key {
            key: Key::Enter, ..
        } => {
            let mut plain = q.plain.clone();
            let next = selection::continue_previous(&plain, &list, part.first, part.end)?
                .apply(&mut plain);
            let mut edit = q.wrap(&plain, next);
            edit.range.end = edit.range.end.max(range.end);
            Some(edit)
        }
        Input::Key {
            key: Key::Tab,
            modifiers,
            ..
        } => change_indent(text, part, cursor, modifiers.shift),
        _ => None,
    }
}

fn change_indent(text: &str, part: &Section<'_>, cursor: CCursorRange, out: bool) -> Option<Edit> {
    let q = &part.quote;
    let list = crate::lists::items(&q.plain);
    // Later runs start at a root without a predecessor or parent.
    let mut clipped = cursor;
    let limit = q.base + text[q.range.clone()].chars().count();
    let reverse = cursor.primary.index < cursor.secondary.index;
    let (far, anchor) = if reverse {
        (&mut clipped.secondary, cursor.secondary)
    } else {
        (&mut clipped.primary, cursor.primary)
    };
    far.index.0 = limit;
    let local = q.local(text, clipped)?;
    let mut plain = q.plain.clone();
    let next = indent(&plain, &list, part.first, local, out)?.apply(&mut plain);
    let mut edit = q.wrap(&plain, next);
    let far = if reverse {
        &mut edit.selection.secondary
    } else {
        &mut edit.selection.primary
    };
    far.index.0 = q.base + edit.replacement.chars().count() + anchor.index.0 - limit;
    Some(edit)
}

// The first pasted list joins the destination only at matching quote
// depth. Render it even when the sibling count stays the same, since
// ordinary renumbering deliberately leaves manual numbers alone then.
fn pasted_block(
    part: &Section<'_>,
    list: &[crate::lists::Item<'_>],
    block: &str,
    quoted: bool,
    after: bool,
) -> Option<String> {
    let q = &part.quote;
    let item = &list[part.first];
    let number = item.number().map(|n| n + u32::from(after));
    let render = |raw: &str| clipboard::render(raw, list, item, number, true);
    if !quoted {
        return Some(
            render(block)?
                .split_inclusive('\n')
                .map(|l| format!("{}{l}", q.prefix))
                .collect(),
        );
    }
    let raw = block.trim_end_matches(['\r', '\n']);
    if depth(raw) != depth(q.prefix) {
        sections(raw, 0, raw.len())?;
        return Some(raw.to_owned());
    }
    let head = Quote::extract(raw, 0);
    let rendered = render(&head.plain)?;
    let mut value = head.wrap(&rendered, CCursorRange::default()).replacement;
    let rest = &raw[head.range.end..];
    if !rest.is_empty() {
        let next = rest.trim_start_matches(['\r', '\n']);
        sections(next, 0, next.len())?;
        value.push_str(rest);
    }
    Some(value)
}

fn paste(
    text: &str,
    parts: &[Section<'_>],
    cursor: CCursorRange,
    block: &str,
    quoted: bool,
) -> Option<Edit> {
    let part = &parts[0];
    let q = &part.quote;
    let list = crate::lists::items(&q.plain);
    let item = &list[part.first];
    let eol = part.eol(text);
    let mut range = part.bounds.start..parts.last()?.bounds.end;
    let value = |after| {
        Some(clipboard::normalize(
            &pasted_block(part, &list, block, quoted, after)?,
            eol,
        ))
    };
    if !cursor.is_empty() {
        if parts.len() == 1 && part.count < 2 {
            return None;
        }
        return Some(splice(text, range, value(false)?));
    }
    let at = byte(text, cursor.primary.index.0);
    let local = byte(&q.plain, q.local_index(text, at));
    if local == item.content && item.content == item.line_end {
        range.end = q.source_offset(item.line_end);
        return Some(splice(text, range, value(false)?));
    }
    if local == item.content || local == item.start {
        let mut edit = splice(text, range.start..range.start, value(false)?);
        edit.replacement.push_str(eol);
        return Some(edit);
    }
    if local == item.line_end || at == range.end {
        return Some(splice(
            text,
            range.end..range.end,
            format!("{eol}{}", value(true)?),
        ));
    }
    None
}

fn merge(text: &str, at: usize, next: usize) -> Option<Edit> {
    let left = Section::new(text, at, at)?;
    let right = Section::new(text, next, next)?;
    let q = &right.quote;
    let list = crate::lists::items(&q.plain);
    let item = &list[right.first];
    if item.start != 0 {
        return None;
    }
    if text[line_start(text, at)..at].trim().is_empty() {
        return None;
    }
    let end = text[..at].trim_end_matches('\r').len();
    let space = if text[..end].ends_with(char::is_whitespace) || item.content == item.line_end {
        ""
    } else {
        " "
    };
    let mut edit = splice(text, end..right.bounds.end, space.into());
    let owner = &crate::lists::items(&left.quote.plain)[left.first];
    let mut tail = splice(&q.plain, 0..item.content, String::new());
    tail.rebase_tail(&q.plain, item, owner.body_column(&left.quote.plain));
    let mut body = q.plain[..item.end].to_owned();
    tail.apply(&mut body);
    for (i, line) in body
        .trim_end_matches(['\r', '\n'])
        .split_inclusive('\n')
        .enumerate()
    {
        if i > 0 {
            edit.replacement.push_str(left.quote.prefix);
        }
        edit.replacement.push_str(line);
    }
    Some(edit)
}

pub(in crate::lists) fn input(
    ui: &Ui,
    text: &str,
    cursor: CCursorRange,
    start: usize,
    at: usize,
    cut: &mut Option<Cut>,
) -> Option<(bool, Option<Edit>)> {
    let (index, event) = ui.input(|i| {
        let index = first_event(&i.events)?;
        Some((index, i.events[index].clone()))
    })?;
    let last = byte(text, cursor.as_sorted_char_range().end.0);
    let block = match &event {
        Input::Paste(s) => s.lines().any(|l| prefix(l).is_some()),
        Input::Copy | Input::Cut => false,
        Input::Key {
            key: Key::ArrowUp | Key::ArrowDown,
            modifiers,
            ..
        } if *modifiers == Modifiers::ALT => false,
        Input::Key {
            key: Key::Enter | Key::Tab,
            modifiers,
            ..
        } if !modifiers.any() || *modifiers == Modifiers::SHIFT => false,
        Input::Key {
            key: Key::Backspace | Key::Delete,
            modifiers,
            ..
        } if !modifiers.any() => false,
        _ => return None,
    };
    let edit = if cursor.is_empty()
        && matches!(
            event,
            Input::Key {
                key: Key::Delete,
                ..
            }
        ) {
        let next = at + text[at..].strip_prefix('\r').map_or(0, |_| 1);
        if text.as_bytes().get(next) != Some(&b'\n')
            || depth(&text[start..]) == depth(&text[next + 1..])
        {
            return None;
        }
        Some(merge(text, at, next + 1)?)
    } else {
        if !block && (cursor.is_empty() || !text[start..last].lines().any(|l| prefix(l).is_some()))
        {
            return None;
        }
        let parts = sections(text, at, last)?;
        if parts.len() == 1
            && last <= parts[0].quote.range.end
            && !block
            && !(parts[0].count > 1 && matches!(event, Input::Copy | Input::Cut))
        {
            return None;
        }
        if let Input::Paste(value) = &event {
            Some(paste(text, &parts, cursor, value, block)?)
        } else {
            selected(text, &parts, cursor, &event, cut, ui)
        }
    };
    ui.input_mut(|i| i.events.remove(index));
    Some((true, edit))
}
