# Getting started

Dutchy is an egui library. Applications own values, selection, visibility,
navigation and action execution. The core UI dependency is egui; the default
`markdown` feature adds its parser. eframe and egui_kittest are development-only.
No web checkout is required.

Add Dutchy to your Cargo project.

```sh
cargo add dutchy-egui
```

Install once during application setup, then compose widgets:

```rust
use dutchy_egui::{Accent, Button, Mode, Text, Theme, egui};

fn initialize(ctx: &egui::Context) {
    dutchy_egui::install(ctx, Theme::new(Accent::Orange, Mode::Light));
}

fn content(ui: &mut egui::Ui) {
    ui.add(Text::heading("Design with clarity.").heading_level(1));
    if ui.add(Button::new("Save changes")).clicked() {
        // Update application state.
    }
}
```

## Themes and typography

Use `Theme::apply` for subsequent theme/motion changes. Choose Orange, Purple,
Crimson, Blue or Green (`Accent::ALL`) in Light/Dark mode; customize semantic
values through `theme.palette`. The installed style also disables egui's
scroll-edge fade so scroll areas keep flat fills. Uppercase is visual;
accessible names retain the host's casing. Text supports family, size, actual
weight, tracking, leading, color, wrapping and egui's italic treatment.

Use `Text::heading_level` to expose a heading in the accessibility tree.
Choose its one-based level from the page hierarchy. The same builder works
with any text size or style, and `Text::heading` also serves as a visual preset
for wordmarks and display samples.

`bundled-fonts` embeds twelve upright faces: Regular/Medium/SemiBold/Bold for
Dutchy Display, Dutchy Body and Dutchy Mono, derived from Space Grotesk, Inter
and JetBrains Mono. Font licenses and renamed-face details are in
[THIRD_PARTY.md](../THIRD_PARTY.md). Use `fonts::extend` with host FontDefinitions,
or `fonts::install` on an existing Context. Host fonts/providers supply glyphs
outside bundled coverage. With `default-features = false`, the host supplies
proportional and monospace fonts and the library embeds no font bytes.

Dutchy fields, selectable text, Markdown and code blocks separate joined
glyphs such as `—>`, `ffi` and `!=` so a selection can highlight just one
character. The layout keeps kerning on either side of the join. A new
shaping run cannot kern across its own boundary. Combining marks, emoji
sequences and other grapheme clusters stay together. Nonselectable labels
retain the font’s normal shaping.

Hosts with a custom `egui::TextEdit` layouter can use
`fonts::layout_editable(ui, job)` in place of `Fonts::layout_job`. The
pass recognizes empty glyphs in egui’s output and reshapes at most twice
to handle overlapping operators. Custom fonts that combine characters
without leaving an empty glyph can still share selection ink.

## Features and showcase

| Feature | Behavior |
| --- | --- |
| `bundled-fonts` (default) | Bundled display, body and mono faces |
| `markdown` (default) | CommonMark parsing via pulldown-cmark; CodeBlock is unconditional |
| `url-images` | ehttp/image-backed HTTP(S) PNG/JPEG loading |
| `png-export` | Image-backed PNG drawing export without HTTP/JPEG |

From a repository checkout, run the native Showcase.

```sh
cargo run --example showcase --all-features
```

The showcase requires bundled fonts; its Markdown page appears when `markdown`
is enabled. Disable default features and enable only `bundled-fonts` for the
parser-free showcase. It uses Glow; rendering tests use WGPU.
The library is renderer-independent. Media pages start with original offline
artwork; select **Use Picsum photos** to request online samples, and **Reload
photos** for an explicit cache refresh. File browsing and drawing Save As are
native host integrations. Tab/Enter/Space and component-specific arrow keys
retain native egui behavior.

See the [documentation index](index.md) for component contracts and examples.
