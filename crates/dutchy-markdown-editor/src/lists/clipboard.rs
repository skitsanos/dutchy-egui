//! Clipboard blocks are Markdown, without editor-specific metadata.
use super::{
    CCursor, CCursorRange, Edit, Input, Item, Shifted, Ui, columns, first_event, indent_prefix,
    items, newline, selection,
};

use std::hash::{DefaultHasher, Hash, Hasher};

// Removing the last children moves the caret to a different level. Remember
// the gap until the next editing event, without keeping clipboard contents.
pub(crate) struct Cut {
    at: usize,
    before: String,
    after: String,
    eol: &'static str,
    fingerprint: u64,
}

impl Cut {
    pub(super) fn new(
        text: &str,
        removal: &Edit,
        start: usize,
        block: &str,
        eol: &'static str,
    ) -> Self {
        Self {
            at: removal.range.start,
            before: text[removal.range.start..start].to_owned(),
            after: text[start + block.len()..removal.range.end].to_owned(),
            eol,
            fingerprint: fingerprint(block),
        }
    }
}

fn fingerprint(block: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    block.lines().for_each(|line| line.hash(&mut hasher));
    hasher.finish()
}

pub(super) fn restore(ui: &Ui, text: &str, cut: &mut Option<Cut>) -> Option<Edit> {
    ui.input_mut(|input| {
        let index = first_event(&input.events)?;
        let gap = cut.take()?;
        let Input::Paste(block) = &input.events[index] else {
            return None;
        };
        if block.is_empty() || fingerprint(block) != gap.fingerprint {
            return None;
        }
        let prefix = text.get(..gap.at)?;
        let mut replacement = gap.before;
        replacement.push_str(&normalize(block, gap.eol));
        let cursor = prefix.chars().count() + replacement.chars().count();
        replacement.push_str(&gap.after);
        input.events.remove(index);
        Some(Edit {
            range: gap.at..gap.at,
            replacement,
            selection: CCursorRange::one(CCursor::new(cursor)),
        })
    })
}

// Outer None delegates to TextEdit. A handled copy has no document edit.
pub(super) fn take(
    ui: &Ui,
    text: &str,
    list: &[Item<'_>],
    i: usize,
    at: usize,
    cursor: CCursorRange,
    cut: &mut Option<Cut>,
) -> Option<Option<Edit>> {
    let (copy, edit) = ui.input_mut(|input| {
        let events = &mut input.events;
        let index = first_event(events)?;
        let item = &list[i];
        let result = match &events[index] {
            event @ (Input::Copy | Input::Cut) if !cursor.is_empty() => {
                let end = selection::selected_end(text, &list[i..], cursor)?;
                let removal = selection::remove(text, list, item.start, end);
                let block = text[item.start..removal.range.end].trim_end_matches(['\r', '\n']);
                let edit = matches!(event, Input::Cut).then(|| {
                    *cut = Some(Cut::new(
                        text,
                        &removal,
                        item.start,
                        block,
                        newline(text, item),
                    ));
                    removal
                });
                (Some(block.to_owned()), edit)
            }
            Input::Paste(block) => (None, Some(paste(text, list, i, at, cursor, block)?)),
            _ => return None,
        };
        events.remove(index);
        Some(result)
    })?;
    if let Some(block) = copy {
        ui.ctx().copy_text(block);
    }
    Some(edit)
}

fn paste(
    text: &str,
    list: &[Item<'_>],
    i: usize,
    at: usize,
    cursor: CCursorRange,
    block: &str,
) -> Option<Edit> {
    let item = &list[i];
    let eol = newline(text, item);
    // End can land between the CR and LF of a Windows line ending.
    let at = at - usize::from(text[..at].ends_with('\r') && text[at..].starts_with('\n'));
    let subtree_end = text[..item.end].trim_end_matches(['\r', '\n']).len();
    let mut before = "";
    let mut after = "";
    let mut number = item.number();
    let range = if !cursor.is_empty() {
        let end = selection::selected_end(text, &list[i..], cursor)?;
        item.start..text[..end].trim_end_matches(['\r', '\n']).len()
    } else if item.content == item.line_end && at == item.content {
        item.start..item.line_end
    } else if at == item.start || at == item.content {
        after = eol;
        item.start..item.start
    } else if at == item.line_end || at == subtree_end {
        before = eol;
        number = number.map(|n| n + 1);
        subtree_end..subtree_end
    } else {
        return None;
    };
    let block = render(block, list, item, number, !cursor.is_empty())?;
    let block = normalize(&block, eol);
    let caret = text[..range.start].chars().count() + before.len() + block.chars().count();
    Some(Edit {
        range,
        replacement: format!("{before}{block}{after}"),
        selection: CCursorRange::one(CCursor::new(caret)),
    })
}

pub(super) fn normalize(block: &str, eol: &str) -> String {
    let block = block.replace("\r\n", "\n");
    if eol == "\n" {
        block
    } else {
        block.replace('\n', eol)
    }
}

// A copied range can start inside a sublist and finish at an outer
// sibling. Parse each return to a shallower level in its own context.
pub(super) fn render<'a>(
    block: &str,
    list: &'a [Item<'a>],
    mut target: &'a Item<'a>,
    mut number: Option<u32>,
    selected: bool,
) -> Option<String> {
    let mut remaining = block.trim_end_matches(['\r', '\n']);
    if remaining.starts_with(['\r', '\n']) || (!selected && !remaining.contains('\n')) {
        return None;
    }
    let mut shifted = Shifted {
        result: String::new(),
        cursor: CCursorRange::default(),
        pos: 0,
    };
    let mut count = 0;
    while !remaining.is_empty() {
        let (source, rest) = fragment(remaining);
        let rows = items(&source);
        count += rows.len();
        append(&mut shifted, &source, &rows, target, &mut number)?;
        if !rest.is_empty()
            && let Some(parent) = target.parent
        {
            target = &list[parent];
            number = target.number().map(|n| n + 1);
        }
        remaining = rest;
    }
    (count >= 2 || (selected && count == 1)).then_some(shifted.result)
}

fn append(
    shifted: &mut Shifted,
    source: &str,
    rows: &[Item<'_>],
    target: &Item<'_>,
    next: &mut Option<u32>,
) -> Option<()> {
    let mut end = 0;
    for row in rows.iter().filter(|row| row.parent.is_none()) {
        if row.start != end {
            return None;
        }
        // Pasted rows join the target's list and take its marker type.
        let marker = next.map_or_else(
            || target.marker.to_owned(),
            |n| {
                *next = Some(n + 1);
                target.numbered(n)
            },
        );
        shifted.append(source, row, target.indent, &marker);
        end = row.end;
    }
    (end == source.len() && end != 0).then_some(())
}

// A deeply nested fragment would otherwise parse as an indented code block.
fn fragment(block: &str) -> (String, &str) {
    let indent = block.len() - block.trim_start_matches([' ', '\t']).len();
    let width = columns(&block[..indent]);
    let mut out = String::new();
    let mut offset = 0;
    for line in block.split_inclusive('\n') {
        let (bytes, consumed) = indent_prefix(line, width);
        if consumed < width && !line.trim().is_empty() {
            break;
        }
        offset += line.len();
        out.push_str(&" ".repeat(consumed.saturating_sub(width)));
        out.push_str(&line[bytes..]);
    }
    (out, &block[offset..])
}
