//! Reconcile sibling lists after both editor commands and native TextEdit edits.
use super::{CCursorRange, Item, Shifted, items};
use std::collections::BTreeMap;

#[derive(Default)]
struct Group {
    members: Vec<usize>,
    previous: Option<usize>,
}

// Match surviving markers outside the changed bytes. Prefer the suffix so
// deleting the first row retains the old list's starting number.
struct Change {
    prefix: usize,
    suffix: usize,
    old_len: usize,
    new_len: usize,
}

impl Change {
    fn between(old: &str, new: &str) -> Self {
        let equal = |(a, b): &(u8, u8)| a == b;
        let suffix = old
            .bytes()
            .rev()
            .zip(new.bytes().rev())
            .take_while(equal)
            .count();
        let prefix = old.bytes().zip(new.bytes()).take_while(equal).count();
        Self {
            prefix,
            suffix,
            old_len: old.len(),
            new_len: new.len(),
        }
    }

    fn original(&self, item: &Item<'_>) -> Option<usize> {
        if item.start >= self.new_len - self.suffix {
            Some(self.old_len - (self.new_len - item.start))
        } else if item.start + item.indent.len() + item.marker.len() <= self.prefix {
            Some(item.start)
        } else {
            None
        }
    }
}

// A list interrupting a paragraph must start at 1. When its first item
// disappears, the parser can temporarily see all remaining rows as prose.
// Probe the first surviving sibling using a same-width marker so offsets
// still address the real source. The parser still excludes fenced code.
fn surviving_items<'a>(old: &[Item<'_>], text: &'a str, change: &Change) -> Vec<Item<'a>> {
    let list = items(text);
    let i = old.partition_point(|item| item.start < change.old_len - change.suffix);
    let Some(item) = old.get(i) else { return list };
    let start = text.len() - (change.old_len - item.start);
    if item.number().is_none_or(|n| n == 1)
        || item.start == item.group
        || (start != 0 && !text[..start].ends_with('\n'))
        || list.binary_search_by_key(&start, |row| row.start).is_ok()
    {
        return list;
    }
    let mut syntax = text.to_owned();
    let at = start + item.indent.len();
    let width = item.marker.len() - 1;
    syntax.replace_range(at..at + width, &format!("{:0width$}", 1));
    super::parse_items(text, &syntax, None)
}

fn markers(old: &[Item<'_>], new: &[Item<'_>], change: Change) -> BTreeMap<usize, String> {
    let mut prior = BTreeMap::new();
    for item in old {
        if let Some(n) = item.number() {
            prior.entry(item.group).or_insert((n, 0)).1 += 1;
        }
    }
    let mut groups = BTreeMap::<usize, Group>::new();
    for (i, item) in new.iter().enumerate() {
        if item.number().is_none() {
            continue;
        }
        let group = groups.entry(item.group).or_default();
        group.members.push(i);
        if group.previous.is_none()
            && let Some(start) = change.original(item)
            && let Ok(index) = old.binary_search_by_key(&start, |o| o.start)
            && old[index].number().is_some()
        {
            group.previous = Some(old[index].group);
        }
    }
    let mut replacements = BTreeMap::new();
    for group in groups.values() {
        let first = &new[group.members[0]];
        let start = match group.previous {
            Some(id) if prior[&id].1 == group.members.len() => continue,
            Some(id) => prior[&id].0,
            None => first.number().unwrap(),
        };
        for (index, &i) in group.members.iter().enumerate() {
            let item = &new[i];
            let number = start + index as u32;
            if item.number() != Some(number) {
                replacements.insert(item.start, item.numbered(number));
            }
        }
    }
    replacements
}

pub fn renumber(old: &str, text: &mut String, selection: CCursorRange) -> Option<CCursorRange> {
    if !text.contains(['.', ')']) {
        return None;
    }
    let previous = items(old);
    let change = Change::between(old, text);
    let list = surviving_items(&previous, text, &change);
    let mut replacements = markers(&previous, &list, change);
    if replacements.is_empty() {
        return None;
    }
    let mut shifted = Shifted {
        result: String::with_capacity(text.len()),
        cursor: selection,
        pos: 0,
    };
    // Each changed marker contributes its width delta to all continuation
    // lines in its subtree, including code blocks and nested lists.
    let mut widths: Vec<(usize, isize)> = Vec::new();
    let mut offset = 0;
    let mut rows = list.iter().peekable();
    for line in text.split_inclusive('\n') {
        while widths.last().is_some_and(|(end, _)| *end <= offset) {
            widths.pop();
        }
        let delta = widths.last().map_or(0, |(_, d)| *d);
        let spaces = line.len() - line.trim_start_matches(' ').len();
        let mut before = spaces;
        let mut prefix = if spaces == 0 && line.trim().is_empty() {
            line[..spaces].to_owned()
        } else {
            " ".repeat(spaces.saturating_add_signed(delta))
        };
        if let Some(item) = rows.next_if(|item| item.start == offset)
            && let Some(marker) = replacements.remove(&offset)
        {
            before = item.indent.len() + item.marker.len();
            prefix.push_str(&item.indent[spaces..]);
            prefix.push_str(&marker);
            widths.push((
                item.end,
                delta + marker.len() as isize - item.marker.len() as isize,
            ));
        }
        shifted.line(line, before, &prefix);
        offset += line.len();
    }
    *text = shifted.result;
    Some(shifted.cursor)
}
