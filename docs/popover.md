# Popover

Use Popover for a compact panel of ordinary egui controls attached to a
trigger. The host supplies its content and owns the open flag. The panel
tries placements around the trigger and scrolls when content exceeds the
available space.

```rust
use dutchy_egui::{Button, Checkbox, Popover};

fn filters(ui: &mut egui::Ui, open: &mut bool, saved_only: &mut bool) {
    Popover::new("filters", open, "Artwork filters").show(
        ui,
        |ui| ui.add(Button::new("Filters")),
        |ui| {
            ui.add(Checkbox::new("saved-only", saved_only, "Saved only"));
            if ui.add(Button::new("Done")).clicked() {
                ui.close();
            }
        },
    );
}
```

Click or use Enter or Space on the trigger to toggle the panel. Tab follows
native focus order through the content and surrounding controls. Escape,
an outside click, or `ui.close()` dismisses the panel. The trigger regains
focus when focus was in the popup. An outside control can receive the same
click and keep its focus.

`PopoverResponse` carries the trigger, the rendered content result, and the
dismissal source. A disabled or clipped trigger closes the panel. The Media
cards page in Showcase demonstrates host-owned filter values.

Selects, comboboxes, date pickers and menus work inside the panel. Their
lists can extend past the surface and still receive clicks without closing
the panel. This also applies to egui popups rendered by the panel's content
with a host-owned open flag, such as `egui::Popup::open_bool`. Escape closes
the child popup first. If the child ignores Escape, Popover closes on the
next frame, and an Escape pressed on that frame reaches the enclosing Modal,
Drawer or host. A child that consumes Escape for its own use keeps Popover
open.
Clicking an unrelated floating panel dismisses Popover.

Use Modal for a blocking dialog. Popover works inside a Modal.

## Limits

- The panel is not modal: it does not trap focus or block the page behind.
- A click outside closes the panel together with any list open inside it.
- One popover per trigger. Nested popovers are not covered; an outer
  Popover takes an Escape pressed on the frame the inner one closes.
- In a window narrower than the panel, the surface spans the full width.
