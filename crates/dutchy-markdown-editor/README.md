# dutchy-markdown-editor

A continuous Markdown writing surface for Dutchy 3 and egui 0.38.1.
Run the notebook with Rust 1.100.1 or later.

```sh
cargo run --locked -p dutchy-markdown-editor --example notebook
```

The same sample appears under **Markdown Editor** in the Showcase. Both
examples keep edits in memory and leave navigation to the host.

## Editing

See the [complete keyboard shortcut reference](SHORTCUTS.md) for macOS,
Windows and Linux. In the Showcase, expand **Keyboard shortcuts** on the
Markdown Editor page.

Click directly in the note. Headings, bold, emphasis, strikethrough, code,
links and bullet markers are styled as you write. Move the caret into a
formatted span to see its delimiters. Move to the start of a heading to
edit its prefix. **Edit source** shows the original Markdown in monospace.
Both views use one native multiline field, selection and undo history.

| Action | macOS | Other desktop platforms |
| --- | --- | --- |
| Toggle bold | ⌘B | Ctrl+B |
| Toggle italic | ⌘I | Ctrl+I |
| Toggle inline code | ⌘E | Ctrl+E |
| Request a link | ⌘Click or ⌘Enter | Ctrl+Click or Ctrl+Enter |

## Lists in live view

- Enter continues a bullet, advances a number or creates an unchecked task.
- Enter across multiple selected list items replaces them and their children
  with one empty item at the first item's level. It keeps the marker style,
  starts tasks unchecked and renumbers following siblings.
- Shift+Enter adds an indented line to the same item, including at nested
  levels. It leaves numbers and checkboxes unchanged. Press Enter on the
  continuation to split at the caret. The text after the caret, later lines
  and children move to a new sibling. At the start of the line, Enter
  turns that line into the sibling without leaving a blank line.
- Shift+Enter across multiple items replaces them and their descendants
  with one continuation on the previous sibling, before its children.
  Selecting the first child continues the parent. With no previous sibling
  or parent, the selection stays intact.
- Enter on an empty item moves up one level. At the top level it ends the list.
- Backspace at the start of the item text moves it up one level with its
  children. At the top level it removes the marker, including any checkbox,
  and keeps the text. This also works on empty items.
- Backspace at the start of a continuation joins it to the previous line.
  Delete at the end of a line joins the next continuation. Both remove
  the indentation and leave the caret at the join.
- Delete before another list item joins that item to the current line, even
  across levels. The first marker and checkbox state stay in place. Children
  of the second item move with its text. On a Mac keyboard, use Fn+Delete.
- With multiple list items selected, Backspace or Delete removes the whole
  items, including children and continuation lines beyond the selection.
  Within a single item, only the selected text is deleted.
- Alt+Up and Alt+Down (Option+Up and Option+Down on macOS) move an item
  or selected siblings by one position. The caret or selection follows.
  Moves stop at the current list boundaries.
- Tab nests an item under its preceding sibling. Shift+Tab promotes it.
  Both shortcuts work from the marker or any indented continuation line.
  Select across items to move them together, including their continuation
  lines and children. Each item moves once, even across several levels.
  If any item cannot move, the selection stays in place. A new ordered
  sublist starts at 1.
- Copy or cut across items to put complete Markdown items on the clipboard,
  including children, continuation lines and task state. Paste a list over
  multiple items to replace them at their level. At the start or end of
  an item, paste multiple items before or after it. An empty marker is reused.
- Click a task box or focus it and press Space to change the Markdown marker.
  The label remains editable. Escape releases focus from the document.

Source view and fenced code keep literal newlines. Inserting, deleting or moving items renumbers affected ordered
lists independently at each level. Existing lists keep their starting number
and delimiter (`1.` or `1)`). Use source view for manual numbering.

## Host contract

Keep one `MarkdownEditor::new(document_id)` with a stable, unique ID per
document. Install Dutchy fonts and theme once. Supply a vertical scroll
area and a mutable Markdown string.

```rust
let result = self.editor.show(ui, &mut self.markdown);
if result.changed {
    self.dirty = true;
}
for link in result.links {
    self.request_navigation(link.href);
}
```

An external text replacement starts a fresh selection and undo history.
The host owns storage and routing. The editor never opens a URL.

## Prototype limits

Live view uses a display-only layout with one character position per
source character. Hidden delimiters occupy zero width. Revealing them
can reflow a line. Outside multi-item selections, copy and cut use the
selected source range, including any syntax in that range.

The editor draws each ASCII character with a glyph of its own, so that the
caret and the selection follow single characters. Font ligatures such as
`->`, `!=` or `ffi` are therefore not formed in a word while it is edited;
the read-only Markdown view may still show them. A ligature that involves
other characters, such as an em dash followed by `>`, is left as the font
shapes it.

Formatting commands toggle whole spans. A selection that starts and ends
with the format loses it; any other selection becomes one span, and spans
of that format inside it are merged. A selection that covers part of a span
is wrapped as written, and markers set across paragraphs stay literal text.
Bold and Italic recognise `*` delimiters only; `_` and `__` emphasis is left
as written and wrapped again.

List commands apply to plain lists. Lists inside block quotes and lazy
continuation lines take native text input: Enter inserts a bare newline and
Tab is not captured. Use source view there.

Tables, images and fenced code
remain editable as text. Full-document parsing and layout suit short
notes. Large-document performance, native IME and screen-reader behavior
still need verification. Supply fallback fonts for unsupported glyphs.
