# Markdown editor shortcuts

Use **Option** for Alt on macOS. On a compact Mac keyboard, **Delete**
is Backspace and **Fn+Delete** deletes forward.

## Live lists

Place the caret in an item or on one of its continuation lines.
Select across siblings to move them together. Their children and
continuation lines travel with them, even beyond the highlight.

| Action | macOS | Windows / Linux |
| --- | --- | --- |
| Move up one sibling | Option+Up | Alt+Up |
| Move down one sibling | Option+Down | Alt+Down |
| Nest under the previous sibling | Tab | Tab |
| Promote one level | Shift+Tab | Shift+Tab |
| Split at the caret or start the next item | Return | Enter |
| Add a continuation line | Shift+Return | Shift+Enter |
| Promote at the start of the item text | Delete | Backspace |
| Join a continuation to the previous line | Delete at start | Backspace at start |
| Merge with the next line or item | Fn+Delete at end | Delete at end |
| Toggle a focused task checkbox | Space | Space |

List commands also work on unindented continuation text and in block
quotes. A change in quote depth starts a separate list. At a boundary,
forward Delete merges the next item into the current one and brings its
children along. Tab and Shift+Tab keep each item at its own quote depth.

Backspace at the start of a second paragraph joins it to the preceding
paragraph of the same item. Delete at the end of the first paragraph
does the same. A nested list between paragraphs prevents the join.

Moving stops at the first or last sibling. A selection crossing separate
lists or parents stays put. Numbered siblings update automatically.
Tab changes the nesting level. Moving up or down keeps it.

An item that changes level joins the list it lands in and takes that
list's marker: a bullet promoted into a numbered list becomes the next
number, and a numbered item nested among bullets becomes a bullet. Task
boxes are kept. An item nested where there is no list yet keeps its own
marker. Siblings left below a promoted item become its children.

Enter on an empty item promotes it or ends a top-level list. At the top
level, Backspace at the start removes the marker and keeps the text.
A new task starts unchecked. Enter over text selected within one line of
an item replaces the selection and splits the item there. A selection that
spans lines inside one item takes a plain newline.

## Multiple selected items

A partial selection across items includes their complete contents.
Ending at the start of the next line excludes that item.
Selections can span quoted and unquoted lists. Enter uses the first
item’s depth and marker. Shift+Enter looks for a previous sibling or
parent at that same quote depth. Copy and cut keep the quote markers.
Paste a quoted list at an item boundary to preserve its explicit depths.

| Action | macOS | Windows / Linux |
| --- | --- | --- |
| Replace with one empty item | Return | Enter |
| Continue the previous sibling | Shift+Return | Shift+Enter |
| Remove selected items | Delete or Fn+Delete | Backspace or Delete |
| Copy complete Markdown items | Cmd+C | Ctrl+C |
| Cut complete Markdown items | Cmd+X | Ctrl+X |
| Paste a list over the selection | Cmd+V | Ctrl+V |

Shift+Enter continues the parent if the selection starts at its first
child. With no previous sibling or parent, the selection stays intact.
Paste multiple items at the start or end of an item to insert before
or after it. Pasting into an empty marker fills it in place. Pasted
items take the marker of the list they join; their own children keep
theirs.

## Formatting and editing

Formatting toggles the Markdown delimiters around a selection. A
selection that starts and ends with the format loses it; any other
selection becomes one span. With no selection, type between the new
delimiters. Link requests go to
the host application in live view.

| Action | macOS | Windows / Linux |
| --- | --- | --- |
| Bold | Cmd+B | Ctrl+B |
| Italic | Cmd+I | Ctrl+I |
| Inline code | Cmd+E | Ctrl+E |
| Request link at caret | Cmd+Return | Ctrl+Enter |
| Request link under pointer | Cmd+Click | Ctrl+Click |
| Select all | Cmd+A | Ctrl+A |
| Copy, cut, paste | Cmd+C, X, V | Ctrl+C, X, V |
| Undo | Cmd+Z | Ctrl+Z |
| Redo | Cmd+Shift+Z or Cmd+Y | Ctrl+Shift+Z or Ctrl+Y |
| Release editor focus | Escape | Escape |
| Move focus outside lists | Tab / Shift+Tab | Tab / Shift+Tab |

Use **Edit source** for literal list syntax. **Live view** restores
list commands. Both views share selection and undo history.
Each task checkbox toggle is a separate undo step. If you type immediately
after a toggle, Undo removes the typing first.

## Cursor and selection

Use the arrows to move. Hold Shift with arrows, Home or End to extend
the selection. Add Shift to word, line or document navigation to select
to that boundary.

| Action | macOS | Windows / Linux |
| --- | --- | --- |
| Previous or next word | Option+Left / Right | Ctrl+Left / Right |
| Start or end of visual line | Cmd+Left / Right | Home / End |
| Start or end of document | Cmd+Up / Down | Ctrl+Home / End |
| Delete previous word | Option+Delete | Ctrl+Backspace |
| Delete next word | Option+Fn+Delete | Ctrl+Delete |
| Delete to paragraph start | Cmd+Delete or Ctrl+U | Ctrl+U |
| Delete to paragraph end | Cmd+Fn+Delete or Ctrl+K | Ctrl+K |

The native egui field also accepts Ctrl+H for Backspace and Ctrl+W to
delete the previous word. Ctrl+Up and Ctrl+Down jump to the document
boundaries on Windows and Linux.

On macOS, Ctrl+A and Ctrl+E move to line boundaries, Ctrl+B and Ctrl+F
move by character, and Ctrl+P and Ctrl+N move by line. These use the
Control key, distinct from Command.

On Windows, Ctrl+Insert copies, Shift+Delete cuts and Shift+Insert pastes.
The host or operating system may reserve some shortcuts.
