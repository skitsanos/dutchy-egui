# Native Rust component roadmap

The Dutchy web system defines the visual language; the Rust library aims
wider, at useful controls for native tools, dashboards and editors.
[Coverage](coverage.md) lists what ships today. This roadmap sets priorities
rather than promising parity with a widget count, and each milestone gets an
Issues Ledger ticket before work starts.

## Recommended next milestones

1. **Filter-builder example.** Compose the shipped [filter controls](chips.md),
   [RangeSlider](form-primitives.md),
   [Combobox](menus-dropdowns.md#free-text-with-suggestions) and SearchInput
   with the MediaCard browser, with keyboard removal, empty states, explicit
   commit behavior and typed host values.
2. **Dashboard charts.** [Sparkline](sparkline.md) ships, and its Showcase page
   pairs it with Stats and DataTable. Bar, donut, gauge and calendar heatmap
   charts can follow the needs of DutchyDash.
3. **Calendar.** A month grid with event markers and range selection over the
   date math already behind DatePicker.

**Prototype before scheduling:** a **TitleBar** for frameless eframe windows
with a drag region, square window controls and a brand slot. It depends on
viewport commands for dragging, minimizing, maximizing and closing, behaves
differently on each desktop platform (macOS keeps native window buttons), and
is a no-op on the web. Verify it per platform before committing to a release.

## Example applications

DutchyMail demonstrates the workbench components. DutchyDash is planned with
the dashboard charts; see [example applications](example-applications.md).

## Further candidates

| Addition | Useful outcome / implementation basis |
| --- | --- |
| CodeBlock highlighting and diff views | Extend the shipped host highlighter hook when applications need richer code presentation |
| JsonInspector / PropertyGrid | Inspect structured application state; compose TreeView, DescriptionList and form primitives |
| LogViewer | Filter, pause and follow logs with List virtualization and bounded host buffers |
| NotificationCenter | Browse dismissed toasts from a host-owned history in a Drawer; Toasts stay the live channel |
| TreeTable | Tree rows with DataTable columns for outlines and nested records |
| AvatarGroup | Stacked avatars with an overflow count and one accessible summary; compose Avatar |
| Reorderable lists / richer drag and drop | Arrange application-owned records with keyboard alternatives |
| PinInput / MaskedInput | Fixed-length code boxes and formatted entry for sign-in and identifier forms |
| HSV/HSL color entry and palette history | Extend the picker; keep persistence with the host |

## Not planned from the web inventory

Hero, Footer, PricingCard, FeatureGrid, NewsletterForm, PageNotFound and the
website header and footer are marketing-page patterns. Their native
equivalents are MenuBar, Toolbar, TitleBar and Sidebar, so they are not ported.

## Existing components worth extending

- DataTable: virtualization on the List row engine, column resizing, inline
  cell editing and a column chooser menu (checked commands from a host
  CommandRegistry) are the most valuable desktop upgrades; pinning and multicolumn sorting follow concrete application needs.
- DatePicker: ranges and locale-aware display; TimePicker: optional 12-hour entry.
- Tabs: drag reordering and an overflow menu.
- Toasts: exit transitions, and the history service noted above.
- Image and Lightbox: zoom and pan on the existing media foundations.
- Select: optional leading icons and shared trailing-slot spacing for sort and
  filter triggers.

Each milestone includes a compelling showcase, accessible names and keyboard
behavior, disabled/read-only handling, state stability, clipping, multiple
themes/scales and useful documentation. Keep runtime dependencies small and
implement focused primitives in repository-owned modules.
