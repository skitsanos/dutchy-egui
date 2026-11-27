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

Use Modal for a blocking dialog. Popover works inside a Modal. The first
version covers one floating surface at a time and inline egui content.
