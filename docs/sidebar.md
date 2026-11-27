# Sidebar

`Sidebar` shows a flat list of application destinations in the layout you
provide. Each `SidebarItem` has a stable key, label and icon, plus an
optional count or divider. The host supplies the active key and handles
requests to navigate.

```rust
use dutchy_egui::{Icon, Sidebar, SidebarItem};

fn navigation(ui: &mut egui::Ui, active: &mut u8, compact: bool) {
    let items = [
        SidebarItem::new(1, "Drafts", Icon::List).count(12),
        SidebarItem::new(2, "Exports", Icon::Download).separator_before(true),
    ];
    if let Some(key) = Sidebar::new("workspace", &items)
        .accessible_name("Workspace")
        .active(active)
        .compact(compact)
        .show(ui)
        .requested
    {
        *active = key;
    }
}
```

Tab enters the sidebar at its remembered row. Up/Down and Home/End move focus
within enabled destinations. Enter or Space requests the focused destination.
Compact mode keeps the accessible labels, hover hints and counts, and the
active destination is exposed as the current page in either mode. Counts
above 99 display as `99+` and retain their full accessible values. The
destinations scroll inside a viewport of at most 384 points; pass
`max_height`, for example the available height, for a taller sidebar. For
hierarchies or virtualized collections, use [TreeView](tree-view.md) or
[List](lists.md).
