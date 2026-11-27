# ThemePicker

ThemePicker groups the standard Dutchy accents, light and dark palettes, and
reduced motion. Accent and mode choices have named radio semantics. Tab moves
between groups and the motion switch. Arrow keys change the focused choice.

```rust
use dutchy_egui::{ThemePicker, ThemePreferences};

// Keep preferences in application state and install the theme at startup.
fn appearance(ui: &mut egui::Ui, preferences: &mut ThemePreferences) {
    if let Some(next) = ThemePicker::new("appearance", *preferences).show(ui).requested {
        *preferences = next;
        next.theme().apply(ui.ctx());
    }
}
```

`requested` contains the proposed preferences. The host decides when to apply
and persist them. Use `.enabled(false)` to keep the choices visible while
blocking changes. Accent tiles wrap to fit a narrow pane.

The group labels, the Light and Dark choices, the switch label, and the
accent names are fixed English text.

`ThemePreferences::theme()` builds a standard Dutchy palette. A host with
custom palette overrides can use the request to build and apply its own theme.
Try the Theme picker page in Showcase or Appearance in DutchyAgent's settings.
