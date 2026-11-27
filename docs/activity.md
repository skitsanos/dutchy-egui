# Activity

Use an Activity feed for recent changes, completed exports, or other read-only
events. Supply unique keys, titles, and formatted times in display order.
Optional descriptions and square tone markers help readers scan the entries.
Put the status in the text so it is available independently of color.

```rust
use dutchy_egui::{Activity, ActivityItem, StatusTone};

let updates = [
    ActivityItem::new("print", "Print archive exported", "Today, 14:32")
        .description("The press-ready files and proof PDF are available in Exports.")
        .tone(StatusTone::Success),
    ActivityItem::new("draft", "Workspace draft created", "Yesterday, 16:45"),
];
Activity::new("updates", &updates)
    .accessible_name("Workspace updates")
    .timeline(true)
    .show(ui);
```

The timeline connects consecutive markers. Titles, times, and descriptions
wrap in narrow panes. An entry with an empty time shows no time line. The feed exposes ordered list items to assistive
technology and preserves their identity across reordering.

The host owns ordering, history, timestamps, and any actions. Activity renders
the supplied slice and an empty slice draws no surface. Use a scroll area for a
long feed or an EmptyState when the empty view needs guidance. Showcase shows
both the plain feed and a narrow timeline.
