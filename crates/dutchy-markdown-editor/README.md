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
  Both shortcuts work from the marker or any continuation line.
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

Live and source views separate ligatures such as `—>`, `!=` and `ffi`
so the caret and selection can reach each character. Kerning stays intact
on either side of a split. The layout does not split a grapheme cluster
such as an accented letter or a family emoji. The same shaping applies to
selectable text in the read-only Markdown view.

Formatting commands toggle whole spans. A selection that starts and ends
with the format loses it; any other selection becomes one span, and spans
of that format inside it are merged. A selection that covers part of a span
is wrapped as written, and markers set across paragraphs stay literal text.
Bold and Italic recognise `*` delimiters only; `_` and `__` emphasis is left
as written and wrapped again.

List commands include unindented paragraph continuations and lists within
a consistent block quote prefix such as `> ` or `> > `. Use source view for
edits across different quote depths or mixed quote prefixes. Backspace and
Delete join paragraphs in the same item without crossing a nested list.

Tables, images and fenced code remain editable as text. Native IME and
screen-reader behavior still need verification. Supply fallback fonts for
unsupported glyphs.

## Large documents

Keep one editor instance per note inside an egui scroll area. For an
unfocused live note of at least 64 KiB opened at the top, the editor
samples up to 8 KiB and displays the first complete group of blocks.
A long unmarked line or a fenced block can instead open from a prefix
when the last incomplete row is out of view.
It estimates the remaining height from later lines in the sample when
possible. The first interaction,
keyboard focus or scrolling near the end of the group builds the full
index from the latest host string. That frame can take longer. The host
still loads the string and should defer expensive offscreen statistics.

An active accessibility tree, an unresolved reference, a missing safe
boundary or a group too short to fill the viewport requires the full
document immediately. Source mode also uses the full index.

Once indexed, notes of at least 32 KiB with multiple groups measure the
visible area, one eighth of a screen beyond each edge, the caret group
and the final group. After the opening group, the editor targets 512 bytes
per group. It waits for a safe block boundary in live view or a newline
in source view. A first visit shapes those groups and keeps them for
return visits. Other lines retain their characters for selection and undo.
Their wrap positions are approximate until measured. The editor keeps the
scroll range steady by distributing corrections across unmeasured groups,
starting below the viewport. Each estimate can adjust by up to 12.5%.
Once those estimates cannot absorb a correction, the scroll range changes
to reflect measured content. Edits and width changes can also change the
range.

If a live group reaches 32 KiB, layout switches to slices targeting
1.5 KiB throughout the note. Newlines stay intact. Long lines split at
soft wraps reported by egui. Mixed paragraphs, fences, lists and tables
share a full parse across slices. Caret movement updates the affected
formatting markers. Typing or deleting letters after a surviving letter
can reuse the parse and distant slices. This shortcut stays within a
slice and excludes ambiguous contexts such as links, possible reference
definitions, entities and HTML.

Enter inside a word can shift the existing parse in prose and fenced
code. Table splits check the row with its header. On plain top-level
ordered labels the editor uses the sibling index to renumber the list,
then parses from the split item onward. Offscreen rows can keep their
glyph buffers when only marker digits change.

For nested Enter and selections, the editor uses the complete affected
parent items to resolve nesting and renumber children. It reparses the
suffix from the first affected parent. Parent ranges larger than 16 KiB,
quoted or fenced content, references and combined input events can still
need the general command path. A selection of letters or spaces between
letters can reuse the same checks as a single newline. Select All lets
egui paint estimated rows without copying their glyph buffers.
Even a local change can move the style data and offsets that follow it. A distant jump starts from
estimated rows, so exact wrap positions can change as preceding text is
measured. The shared task index supplies keyboard and accessibility order
even for estimated rows. Independent groups can still require full layout
on Tab. Large selections, list commands and accessibility clients can also
require document-wide work.

Run `cargo bench -p dutchy-markdown-editor --bench large_documents` from
the workspace. Set `DUTCHY_BENCH_NOTE` to a long UTF-8 Markdown file to use
it instead of the generated 5–200 kB samples. Set `DUTCHY_BENCH_OPEN_ONLY=1` to
stop after the opening frame for memory measurements. The full benchmark
times opening, first focus after resizing and the first jump to the middle
separately. It reports medians of 11 frames
for resizing from 500 to 850 points, idle, scrolling, moving right and typing.
The last column counts rows submitted for the final scroll frame. Times
include CPU tessellation and exclude GPU painting and native accessibility
clients.

Set `DUTCHY_BENCH_JUMPS=1` to benchmark the 200 kB sample or the supplied
note after indexing. This visits 11 distant offsets, revisits them in
the same order and then scrolls 80 points per frame for 60 frames. The
first jump to the middle is also included in the first-visit median.

Use `DUTCHY_BENCH_BLOCK=1` with `DUTCHY_BENCH_NOTE` to compare a single
paragraph, a fenced code block and a sectioned note of the same size.
It measures passive opening at 850 points, first focus, median reflow
across seven widths from 500 to 800 points, a jump to the middle and
idle frames. Set `DUTCHY_BENCH_MIXED=1` for the same measurements on
four generated 200,000-byte notes dominated by a formatted paragraph,
a code fence, a nested task list or a table. These generated samples
take precedence over the supplied file.

Set `DUTCHY_BENCH_EDIT=1` for the same four samples. The benchmark places
the caret inside “Café” near the middle of the source and reports median
frame times for 11 arrow moves, 11 insertions and 11 Backspaces. It checks
the insertion position and restoration of the original text. Separate
frames measure AccessKit tree generation, Select All and Tab. Enter runs
in a fresh editor at the same text position. These are CPU measurements
and exclude screen reader and platform adapter processing.

Set `DUTCHY_BENCH_STRUCTURAL=1` to isolate Select All and Enter in
separate editors on those samples. The first frame for each command
starts with the document indexed and the caret near the midpoint.
Repeat times are medians of five more attempts after resetting the
caret and undoing each split. The benchmark also reports the cost of
a frame with the selection still active.

Set `DUTCHY_BENCH_NESTED=1` for first and repeated Enter timings on
the same four indexed notes. Each case splits a nested task, replaces
a selection across numbered items and replaces “af” in “Café”. The
list-heavy note also tests a selection starting in a child task and a
41-item selection. The other notes use the short list near the end.
The benchmark checks the edited text and undoes each change.
