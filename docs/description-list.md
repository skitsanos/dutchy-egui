# DescriptionList

Use a description list for read-only metadata such as release details, file
properties, and identifiers. The host supplies unique keys and plain-text
labels and values.

```rust
use dutchy_egui::{DescriptionItem, DescriptionList};

let rows = [
    DescriptionItem::new("project", "Project", "North Canal Atlas"),
    DescriptionItem::new("release", "Release ID", "atlas-2026-11").copyable(true),
];
let result = DescriptionList::new("release-details", &rows)
    .accessible_name("Release details")
    .show(ui);
if result.copied == Some("release") {
    // Update host feedback if needed.
}
```

Labels and values wrap in aligned columns. At narrow widths, each label
stacks above its value. Use the containing egui UI to constrain width or
provide scrolling.

Each opt-in copy button has a `Copy {label}` accessible name and a Tab stop.
It sends the original value, including line breaks and trailing spaces, to
egui's clipboard integration. The result identifies the copied row for host
feedback. Use `.enabled(false)` to disable copy actions while keeping the
details visible. Tabbing to a copy button scrolls it into view.

## Limits

- Labels and values are plain text. There are no custom value widgets,
  links, or badges.
- The label column is 160 points wide and cannot be changed.
- The list shows no copied state. Use the returned key for a toast or a
  status line.
- An empty slice renders nothing; show an EmptyState when that matters.
