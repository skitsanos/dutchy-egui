# Markdown

`Markdown` renders host-owned CommonMark text from the shared tokens. The host
keeps the source string; the widget parses it with pulldown-cmark once per
change (the tree is cached in egui memory under the widget ID) and walks the
cached tree every pass. Every visual decision is repository-owned: headings,
paragraphs, links, lists, quotes, code and tables reuse `Text`, `Image`,
`CodeBlock`, the focus policy and the geometry tokens in `tokens::markdown`.

```rust
use dutchy_egui::{LinkPolicy, Markdown};

fn notes_ui(ui: &mut egui::Ui, source: &str, route: &mut Option<String>) {
    let result = Markdown::new("release-notes", source)
        .accessible_name("Release notes")
        .links(LinkPolicy::Report)
        .line_numbers(true)
        .show(ui);
    for link in result.links {
        if link.fragment().is_none() && !link.is_external() {
            *route = Some(link.href); // relative destinations belong to the host
        }
    }
}
```

The `markdown` feature is enabled by default and adds pulldown-cmark 0.13.6
without its default features (parser only: `bitflags`, `memchr`, `unicase`).
Disable default features and re-enable `bundled-fonts` for a parser-free build;
`CodeBlock` stays available either way.

## Supported syntax

CommonMark plus GitHub tables, strikethrough, task lists, heading attributes
(`{#id}`) and callouts (`> [!NOTE]`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`).
Smart punctuation is opt-in through `.smart_punctuation(true)`. Footnotes,
math, definition lists, wiki links and raw HTML are not rendered: footnote and
math syntax stays literal text, inline HTML other than `<br>` is dropped, and an
HTML block contributes only its text content as a muted paragraph.

## Typography and geometry

| Markdown | Treatment |
| --- | --- |
| `#` / `##` | Display bold, uppercase, 36 / 30 points, tighter / tight tracking |
| `###` – `#####` | Display bold mixed case, 24 / 20 / 18 points |
| `######` | Mono uppercase 12-point label in muted text |
| Paragraph | Body 16 points, 1.5 line height; `**strong**` bold, `*emphasis*` italic, `~~strike~~` one-point strikethrough |
| `` `code` `` | Mono at the surrounding size on the muted surface, two-point background expansion |
| Link | Accent color with a one-point underline; two points on hover or keyboard focus, plus the shared focus ring |
| `>` quote | Four-point accent rule, 16-point padding, muted text |
| `> [!KIND]` | Rule and mono label in the status color (Note info, Tip success, Important accent, Warning warning, Caution destructive); regular text |
| `-` list | Six-point filled square, then an outlined square, then a four-point square per nesting level |
| `1.` list | Mono medium 14-point numbers in muted text, right-aligned to the widest number |
| `- [x]` | Read-only 16-point task box: accent fill with a check, or background with the border |
| Fenced code | `CodeBlock`: muted surface, one-point border, mono 14-point text, language label, outline Copy control, optional line numbers, horizontal scrolling, 480-point height cap |
| Table | Content-sized columns, muted uppercase header, 16 × 8 cell padding, one-point row separators, two-point outer border |
| `---` | Two-point border-colored rule |
| Image | `Image` with alt text and the title as caption; `.images(false)` shows muted italic alt text |

Blocks are separated by 16 points; headings add 8 more above. List items are
4 points apart and the blocks of a loose item 8. `.heading_offset(n)` renders
`#` as level `1 + n`, clamped to six, for documents embedded under a host title.

Tables take their natural width. When that exceeds the available width, every
column gives up the slack above its widest word in proportion, so words never
break mid-column; if the widest words alone overflow, the table scrolls
horizontally. Alignment follows the delimiter row.

## Links

Every activation is returned in `MarkdownResponse::links` as a `MarkdownLink`
with `href`, `title` and visible `text`, in document order. `LinkPolicy::Open`
(default) also opens `http(s)` and `mailto` destinations through
`Context::open_url` in a new tab and scrolls `#fragment` destinations to the
heading that owns the anchor; relative destinations are only reported.
Other URI schemes are reported without native opening; scheme recognition is
case-insensitive. `LinkPolicy::Report` never navigates. Anchors follow GitHub
rules: lowercase, spaces become hyphens, hyphens and underscores stay, other
punctuation drops, and repeated anchors receive `-1`, `-2` suffixes. Heading
attributes override them.

Each link is one focusable widget with the Link role, its destination as the
URL and the title as description and tooltip. Tab reaches it once even when it
wraps over several rows; Enter or Space activate it; the pointer gets a hand
cursor over every row. Continuation rows share the first row's identity.

## Accessibility

The region is a Document named by `.accessible_name` ("Document" by default).
Headings carry the Heading role with their rendered level and the text as
written (uppercase is visual). Paragraphs, lists, items, block quotes, tables
with row and column counts, column headers, cells, read-only check boxes and
code (with the code text as value) expose their roles. Links and the Copy
control are the only inputs; both are named.

## Limits

Inline images render as their alt text; only image-only paragraphs (including
linked badges, whose link is dropped) become figures. Images need host-installed
loaders; `url-images` covers HTTP(S) PNG/JPEG. Tables have no column spans or
row headers. Code blocks keep host highlighting optional: pass a
`CodeHighlighter` that returns colored byte spans built with `CodeSpan::new`. Text selection spans one
block at a time. Percent-encoded fragments must match the anchor text exactly.
Nested tables inside lists wrap at the item width.

## Editing Markdown

The unpublished `dutchy-markdown-editor` workspace crate adds continuous editing
without adding an editor to the base library's runtime dependencies. Run
`cargo run --example showcase` and choose **Markdown Editor**, or run
`cargo run -p dutchy-markdown-editor --example notebook`.

The [keyboard shortcut reference](https://github.com/skitsanos/dutchy-egui/blob/main/crates/dutchy-markdown-editor/SHORTCUTS.md)
covers editing, navigation and list commands on macOS, Windows and Linux.
The Showcase displays the same reference under **Keyboard shortcuts**.

Keep one `MarkdownEditor::new(document_id)` per document. Pass a mutable
Markdown string to `editor.show(ui, &mut source)`. The host handles
`changed` and requested `links`. The prototype never opens a link or
persists a note. Type directly in the document and select across paragraphs.
Inline markers appear near the caret. **Edit source** and **Live view**
share the same selection and undo history. Replacing the document externally
resets both.

Use Command on macOS or Control elsewhere with B for bold, I for italic,
E for inline code, or Enter to request the link at the caret. A modified
click with the same modifier also reports a link. Clipboard operations use
the selected Markdown source. Tables and images remain text.

In live view, Enter continues bullet, numbered and task lists. A new task
starts unchecked. Enter on an empty item moves up one level or exits a
top-level list. Shift+Enter adds a line aligned with the item text without
adding a marker or advancing the number. Enter on a continuation splits the
item at the caret. The remaining text and children move to a sibling at
the same level, and later siblings renumber. At the start of a continuation
or on an empty one, Enter reuses the line for the new marker.
The source uses a newline and indentation, which Markdown readers may render
as a soft break. From a marker or a continuation line, Tab nests
the whole item under its preceding sibling and Shift+Tab promotes it.
Select text across items to move them in one undoable edit. Each selected
item carries its continuation lines and children, even if the selection
ends inside the item. Children of a selected parent move only once.
Ending at the start of the next line excludes that item. If the selection
extends into unrelated prose or any item cannot move a level, the
document stays unchanged.

Alt+Up and Alt+Down (Option+Up and Option+Down on macOS) swap the current
item or selected siblings with the adjacent sibling. Children, continuation
lines and the selection move together. Numbered items keep the list's
starting number. A move stops at the list boundary or if the selection
extends into another parent or list.

When a selection spans multiple items, Enter replaces them with one
empty item. This includes any children and continuation lines beyond
the selection. The first item in document order sets the level and marker
style, even for a backward selection. Tasks start unchecked. The caret
lands after the marker, ready to type. A second Enter on the empty item
promotes it or exits the list.

Shift+Enter replaces the same range with a continuation on the previous
sibling. The caret lands after the indentation, before any children that
sibling already has. If the selection starts at the first child, the new
line continues the parent. With no previous sibling or parent, Shift+Enter
leaves the selection unchanged. Remaining siblings renumber automatically.

Backspace and Delete remove the same items and descendants in one
undoable edit. The caret moves to the start
of the next surviving item's text when available. Selections within one
item or across unrelated prose use ordinary text deletion.

Copy and cut across multiple items include the full Markdown of each
item, even children and continuation lines outside the highlight. Cut
renumbers the remaining siblings. Pasting immediately after cutting
restores the original nesting, even when the last child was removed.

Paste a Markdown list over multiple selected items to replace their
subtrees. The first destination item sets the indentation and ordered
marker format. At the start of an item, a multi-item paste inserts before
it. At the end, it inserts after its children. An empty item accepts the
block in place. Plain text, mid-label pastes, single-item text selections
and source view use ordinary text editing.

Backspace before the first character of an item promotes it one level.
At the top level, Backspace removes the marker and any checkbox, leaving
the text in place. On a continuation line, Backspace at the start joins
the previous line and forward Delete at the end joins the next one.
Joining lines within an item leaves numbering alone. Joining another item
keeps the first marker and task state and renumbers the remaining items.
A blank separator between items prevents the merge. Within one item,
Backspace or Delete joins adjacent paragraphs across the separator.
A paragraph after a nested list aligns with its parent. Promoting an
empty item removes the blank separator before its first child so the
child stays nested.

Unindented lines that Markdown treats as paragraph continuations align
with the item text and use the same commands. Equivalent quote prefixes
such as `>> ` and `> > ` share a numbering sequence. Changing quote depth
starts a separate list. Nesting and sibling moves stay within that list.

A selection can cross quote boundaries. Delete, Backspace, cut and copy
include whole items with children and continuations. Copy and cut keep
the quote markers. Pasting a quoted list at an item boundary preserves
its explicit quote depths. When the first pasted list matches the
destination quote depth, its items adopt the destination’s marker,
indentation and numbering. Enter replaces the selection at the first
item’s level. Shift+Enter requires a previous sibling or parent at the
same quote depth. With no selection, forward Delete at the end of an
item can merge the next item across a quote boundary. Its children
adopt the receiving item’s quote depth and indentation.

Click a task box or focus it and press Space to update its marker.
In live view, Up and Down land at the start of the task label when
the target column falls on the checkbox or its indentation. Shift
extends the selection to that same position. Use source view to edit
the literal marker.
Inserting, deleting or moving numbered items updates the Markdown for
each affected list. Existing lists keep their starting number. New ordered
sublists start at 1. Source mode leaves list syntax literal.

The editor reuses groups of complete Markdown blocks and their laid-out rows
across frames. Ordinary typing updates the active group. Moving the caret
can also change the group it left as formatting markers disappear. Structural
edits rebuild the block index, and list commands can scan the whole source.
When a group reaches 32 KiB, the editor lays out the note in smaller
slices at line breaks and soft wraps. These boundaries add no source
characters. Mixed notes keep one shared parse so a visible continuation
can align with an offscreen list marker. Table rows retain the editor's
existing pipe syntax and spacing. Caret moves reuse the parse and update the
delimiters that change visibility. Edits within words can reuse distant
slices. Enter can reuse the parse when splitting a word in prose or
fenced code, and can check a table row against its header. For simple
top-level ordered labels it renumbers from the sibling index and
reparses from the split item. Enter on nested items and selections can
use the affected parent items to resolve indentation and numbering.
The editor still reparses the suffix from the first affected parent.
Select All highlights text without duplicating those rows' glyph buffers.
Structural edits, possible reference definitions and changes
across slice boundaries can still require parsing the whole note.
The shared parse also supplies task order for Tab and accessibility
without laying out every intervening line.

The host supplies the scroll area. When opening a live note of at least
64 KiB at the top without focus, the editor tries to fill the viewport
from the first 8 KiB. It builds the full index on interaction or when
scrolling beyond the opening group. Active accessibility clients,
unresolved references and insufficient lookahead require immediate
indexing. A long plain line or fence can display a partial block when
its unfinished row is below the viewport. Hosts can defer word counts until visible.

For indexed notes of at least 32 KiB, the editor measures groups within
one eighth of a screen of the viewport, the caret group and the final
group. Smaller groups after the opening section reduce the work on a
first visit. Other groups keep their source characters
and estimated heights until visited. Resizing uses the first visible text
as a scroll anchor. The editor distributes small height
corrections across unmeasured groups to keep the scroll thumb steady.
The range can still change after edits, reflow or full measurement.
Painting includes one extra row at each edge. See the
[editor benchmark](https://github.com/skitsanos/dutchy-egui/blob/main/crates/dutchy-markdown-editor/README.md#large-documents)
for the workload and how to measure it.
Supply fallback fonts for glyphs absent from the bundled faces.
