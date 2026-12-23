//! Parser-backed list commands. Indentation is relative to the parent marker,
//! so an ordered item such as "10. " can own a four-space nested list.
mod clipboard;
mod continuation;
mod deletion;
mod indentation;
mod movement;
mod numbering;
mod quoted;
mod selection;
pub(crate) mod split;
mod syntax;
use super::commands::byte;
pub(super) use clipboard::Cut;
pub(super) use continuation::is_continuation;
use dutchy_egui::egui::Event as Input;
use dutchy_egui::egui::{
    Key, Modifiers, Ui,
    text::{CCursor, CCursorRange},
};
use indentation::indent;
use pulldown_cmark::{Event, Options, Tag};
pub(super) use quoted::prefix as quote_prefix;
pub use quoted::renumber;
#[cfg(test)]
pub(crate) use syntax::PARSED;
pub(super) use syntax::Syntax;

pub(super) struct Item<'a> {
    group: usize,
    pub(super) start: usize,
    pub(super) end: usize,
    indent: &'a str,
    marker: &'a str,
    task: bool,
    pub(super) content: usize,
    line_end: usize,
    parent: Option<usize>,
}

impl<'a> Item<'a> {
    pub(super) fn parse(
        text: &'a str,
        offset: usize,
        end: usize,
        group: usize,
        parent: Option<usize>,
    ) -> Option<Self> {
        let marker_at = marker_start(text, offset);
        let start = line_start(text, marker_at);
        let indent = &text[start..marker_at];
        if !indent.trim().is_empty() {
            return None;
        }
        let line = text[marker_at..].split(['\n', '\r']).next()?;
        let marker = line.split_whitespace().next()?;
        let rest = line[marker.len()..].trim_start();
        let task = rest
            .get(..3)
            .is_some_and(|s| matches!(s, "[ ]" | "[x]" | "[X]"))
            && (rest.len() == 3 || rest[3..].starts_with(char::is_whitespace));
        let body = if task { rest[3..].trim_start() } else { rest };
        let line_end = marker_at + line.len();
        Some(Self {
            group,
            start,
            end,
            indent,
            marker,
            task,
            content: line_end - body.len(),
            line_end,
            parent,
        })
    }

    fn number(&self) -> Option<u32> {
        self.marker.strip_suffix(['.', ')'])?.parse().ok()
    }

    fn numbered(&self, n: u32) -> String {
        format!("{n}{}", &self.marker[self.marker.len() - 1..])
    }

    fn next_prefix(&self) -> (String, usize) {
        let marker = self
            .number()
            .map_or_else(|| self.marker.to_owned(), |n| self.numbered(n + 1));
        (
            self.prefix(&marker),
            columns(self.indent) + marker.len() + 1,
        )
    }

    fn prefix(&self, marker: &str) -> String {
        let task = if self.task { "[ ] " } else { "" };
        format!("{}{marker} {task}", self.indent)
    }
}

pub(super) fn marker_start(text: &str, offset: usize) -> usize {
    // Offset ranges of tab-indented items can include leading whitespace.
    text.len()
        - text[offset..]
            .trim_start_matches([' ', '\t', '\r', '\n'])
            .len()
}

pub(super) fn line_start(text: &str, at: usize) -> usize {
    text[..at].rfind('\n').map_or(0, |i| i + 1)
}

fn items(text: &str) -> Vec<Item<'_>> {
    parse_items(text, text, None)
}

fn parse_items<'a>(text: &'a str, syntax: &str, active_line: Option<usize>) -> Vec<Item<'a>> {
    let mut list: Vec<Item<'_>> = Vec::new();
    let mut parent = None;
    let mut groups = Vec::new();
    for (event, span) in Syntax::new(syntax).events(Options::ENABLE_TASKLISTS) {
        match event {
            // Code can be inside an item and share its continuation indentation.
            Event::Start(Tag::CodeBlock(_))
                if active_line.is_some_and(|start| {
                    line_start(text, span.start) <= start && start < span.end
                }) =>
            {
                return Vec::new();
            }
            Event::Start(Tag::List(_)) => groups.push(span.start),
            Event::End(pulldown_cmark::TagEnd::List(_)) => {
                groups.pop();
            }
            Event::Start(Tag::Item) => {
                // The span of a tab-indented item starts on the line before
                // it. Its marker shows which items still enclose it.
                let marker = marker_start(text, span.start);
                while let Some(i) = parent {
                    let item: &Item<'_> = &list[i];
                    if item.end > marker {
                        break;
                    }
                    parent = item.parent;
                }
                if let Some(item) =
                    Item::parse(text, span.start, span.end, *groups.last().unwrap(), parent)
                {
                    parent = Some(list.len());
                    list.push(item);
                }
            }
            _ => {}
        }
    }
    list
}

pub struct Edit {
    range: std::ops::Range<usize>,
    replacement: String,
    selection: CCursorRange,
}

impl Edit {
    // A split or merge can change the marker width. Keep the remaining
    // lines and descendants aligned with their new owner's body.
    fn rebase_tail(&mut self, text: &str, item: &Item<'_>, to: usize) {
        let from = item.body_column(text);
        if from == to {
            return;
        }
        let mut lines = text[self.range.end..item.end].split_inclusive('\n');
        if let Some(first) = lines.next() {
            self.replacement.push_str(first);
        }
        for line in lines {
            let (bytes, width) = indent_prefix(line, from);
            if width < from {
                self.replacement.push_str(line);
            } else {
                self.replacement.push_str(&" ".repeat(width - from + to));
                self.replacement.push_str(&line[bytes..]);
            }
        }
        self.range.end = item.end;
    }

    pub fn apply(self, text: &mut String) -> CCursorRange {
        text.replace_range(self.range, &self.replacement);
        self.selection
    }
}

fn newline(text: &str, item: &Item<'_>) -> &'static str {
    if text[item.line_end..].starts_with("\r\n") || text[..item.start].ends_with("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

// Keep both selection endpoints in character coordinates, including reversed
// selections and endpoints exactly at the start of a line.
struct Shifted {
    result: String,
    cursor: CCursorRange,
    pos: usize,
}

impl Shifted {
    fn append(&mut self, text: &str, item: &Item<'_>, to: &str, marker: &str) {
        let mut lines = text[item.start..item.end].split_inclusive('\n');
        if let Some(first) = lines.next() {
            self.line(
                first,
                item.indent.len() + item.marker.len(),
                &format!("{to}{marker}"),
            );
        }
        // A tab in the marker indentation may correspond to several spaces
        // on a Shift+Enter line. Move descendants by columns, not bytes.
        let from = item.body_column(text);
        let target = item.body_after(text, columns(to) + marker.len());
        for line in lines {
            if line.starts_with(['\r', '\n']) {
                self.line(line, 0, "");
                continue;
            }
            // Leave whitespace inside the body (e.g. fenced code) intact.
            let (bytes, width) = indent_prefix(line, from);
            let shifted = (width + target).saturating_sub(from);
            self.line(line, bytes, &" ".repeat(shifted));
        }
    }

    fn line(&mut self, line: &str, before: usize, after: &str) {
        for c in [&mut self.cursor.primary, &mut self.cursor.secondary] {
            if c.index.0 > self.pos {
                let relative = c.index.0 - self.pos;
                c.index.0 = self.pos + (relative + after.len()).saturating_sub(before);
            }
        }
        self.result.push_str(after);
        self.result.push_str(&line[before..]);
        self.pos += after.len() + line[before..].chars().count();
    }
}

// Only the first editing event can rely on the caret from the previous frame.
fn first_event(events: &[Input]) -> Option<usize> {
    events.iter().position(|event| {
        matches!(
            event,
            Input::Key { pressed: true, .. }
                | Input::Text(_)
                | Input::Paste(_)
                | Input::Copy
                | Input::Cut
                | Input::Ime(_)
                | Input::PointerButton { pressed: true, .. }
        )
    })
}

fn first_key(events: &[Input]) -> Option<(usize, Key, Modifiers)> {
    let index = first_event(events)?;
    match &events[index] {
        Input::Key { key, modifiers, .. } => Some((index, *key, *modifiers)),
        _ => None,
    }
}

// All other input needs only the already parsed Tab focus policy.
pub(super) fn has_command(ui: &Ui, text: &str, selection: CCursorRange) -> bool {
    ui.input(|input| {
        input.events.iter().any(|e| match e {
            Input::Copy | Input::Cut | Input::Paste(_) => true,
            Input::Key {
                key,
                modifiers,
                pressed: true,
                ..
            } => {
                // Inside a word neither deletion can reach a list boundary.
                if selection.is_empty() && matches!(key, Key::Backspace | Key::Delete) {
                    let at = byte(text, selection.primary.index.0);
                    if text[..at].ends_with(char::is_alphabetic)
                        && text[at..].starts_with(char::is_alphabetic)
                    {
                        return false;
                    }
                }
                matches!(key, Key::Tab | Key::Enter | Key::Backspace | Key::Delete)
                    || (*modifiers == Modifiers::ALT
                        && matches!(key, Key::ArrowUp | Key::ArrowDown))
            }
            _ => false,
        })
    })
}

/// Only capture Tab on actual Markdown list lines. Outside lists the native
/// focus traversal (and literal Enter inside code fences) remains intact.
pub fn input(
    ui: &Ui,
    text: &str,
    selection: CCursorRange,
    cut: &mut Option<Cut>,
) -> (bool, Option<Edit>) {
    let at = byte(text, selection.as_sorted_char_range().start.0);
    let start = line_start(text, at);
    if cut.is_some()
        && let Some(edit) = clipboard::restore(ui, text, cut)
    {
        return (true, Some(edit));
    }
    if let Some(result) = quoted::boundary::input(ui, text, selection, start, at, cut) {
        return result;
    }
    if quoted::prefix(&text[start..]).is_some() {
        return quoted::input(ui, text, selection, start);
    }
    plain_input(ui, text, selection, cut, "")
}

fn plain_input(
    ui: &Ui,
    text: &str,
    selection: CCursorRange,
    cut: &mut Option<Cut>,
    quote: &str,
) -> (bool, Option<Edit>) {
    let at = byte(text, selection.as_sorted_char_range().start.0);
    let start = line_start(text, at);
    if !continuation::candidate(text, start) {
        return (false, None);
    }
    let list = parse_items(text, text, Some(start));
    let Some(i) = list
        .iter()
        .rposition(|item| item.start <= start && start < item.end)
    else {
        return (false, None);
    };
    // egui needs the Tab focus lock on the frame before the key arrives.
    // Use the entire line so Home and reversed selections also work.
    let marker = list[i].start == start;
    if !marker && !continuation::is_line(text, &list[i], start) {
        return (false, None);
    }
    if let Some(edit) = clipboard::take(ui, text, &list, i, at, selection, cut) {
        return (true, edit);
    }
    let direction = ui.input_mut(|input| {
        if input.consume_key(Modifiers::SHIFT, Key::Tab) {
            Some(true)
        } else if input.consume_key(Modifiers::NONE, Key::Tab) {
            Some(false)
        } else {
            None
        }
    });
    if let Some(out) = direction {
        return (true, indent(text, &list, i, selection, out));
    }
    let edit = ui.input_mut(|input| {
        let events = &mut input.events;
        if let Some((index, key @ (Key::ArrowUp | Key::ArrowDown), modifiers)) = first_key(events)
            && modifiers == Modifiers::ALT
        {
            events.remove(index);
            return movement::reorder(text, &list, i, selection, key == Key::ArrowDown);
        }
        let edit = if selection.is_empty() {
            deletion::take(events, text, &list, i, at, selection)
        } else {
            selection::take(events, text, &list, i, selection)
        };
        edit.or_else(|| continuation::take(events, text, &list, i, at, selection, quote))
    });
    (true, edit)
}

impl Item<'_> {
    pub(super) fn body_column(&self, text: &str) -> usize {
        self.body_after(text, columns(self.indent) + self.marker.len())
    }

    fn body_after(&self, text: &str, marker: usize) -> usize {
        let marker_end = self.start + self.indent.len() + self.marker.len();
        let rest = &text[marker_end..self.line_end];
        let padding = rest.len() - rest.trim_start_matches([' ', '\t']).len();
        let body = rest[..padding].bytes().fold(marker, advance);
        // Markdown allows one to four spaces of marker padding.
        if (1..=4).contains(&(body - marker)) {
            body
        } else {
            marker + 1
        }
    }
}

fn advance(column: usize, b: u8) -> usize {
    column + if b == b'\t' { 4 - column % 4 } else { 1 }
}

fn columns(prefix: &str) -> usize {
    prefix.bytes().fold(0, advance)
}

fn indent_prefix(line: &str, limit: usize) -> (usize, usize) {
    let mut width = 0;
    for (i, b) in line.bytes().enumerate() {
        if width >= limit || !matches!(b, b' ' | b'\t') {
            return (i, width);
        }
        width = advance(width, b);
    }
    (line.len(), width)
}
