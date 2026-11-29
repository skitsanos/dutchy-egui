# Native Rust component roadmap

The Dutchy web system defines the visual language; the Rust library aims
wider, at useful controls for native tools, dashboards and editors.
[Coverage](coverage.md) lists what ships today. This roadmap sets priorities
rather than promising parity with a widget count, and each milestone gets an
Issues Ledger ticket before work starts.

## Recommended next milestones

1. **Workbench building blocks.** [PathInput](forms.md#path-input) pairs a path
   field with a typed browse request and demonstrates the three picker modes
   in Showcase. [InlineEdit](inline-edit.md), [StatusBar](status-bar.md) and
   [Avatar](avatar.md) also ship for this milestone. See
   [example applications](example-applications.md) for workbench compositions.
2. **Powerful filtering.** [Chip](chips.md) provides independent toggle and
   remove actions, and [FilterChipGroup](chips.md#filter-chip-groups) groups
   keyed filters with host-owned selection. [TagInput](chips.md#tag-input)
   adds a draft and keyed add and remove requests for host-owned tags.
   [MultiSelect](chips.md#multi-select) combines fuzzy catalog search with
   removable Chips and host-owned selection.
   [RangeSlider](form-primitives.md) edits a low and a high value on the
   Slider rail.
   [Combobox](menus-dropdowns.md#free-text-with-suggestions) accepts free
   text with suggestions where SearchableSelect only commits an option. The
   repository-owned [fuzzy scorer](fuzzy-search.md) ranks CommandPalette,
   SearchableSelect, MultiSelect and Combobox results and marks matched
   glyphs. List type-ahead stays a prefix search. Compose a filter-builder example with SearchInput and the MediaCard browser,
   with keyboard removal, empty states, explicit commit behavior and typed
   host values.
3. **Small wins.** [Dialog presets](modals-drawers.md#dialog-presets) ship
   with typed results and an optional exact-text confirmation.
   [DescriptionList](description-list.md) ships with aligned, wrapping label
   and value rows and optional copy actions. [Activity](activity.md) adds a
   read-only feed and a timeline. [ThemePicker](theme-picker.md) groups preset
   accents, light and dark appearance, and reduced motion.
   [Popover](popover.md) gives ordinary controls an anchored surface and
   houses the artwork filters in Showcase.
   [Sidebar](sidebar.md) ships with labels, counts and a compact icon rail.
   The Showcase export workspace pairs it with
   [OptionTileGroup](form-primitives.md#option-tiles), a
   [split modal](modals-drawers.md#preview-and-form) and a
   [resizable textarea](forms.md#resizable-textarea).
4. **Dashboards.** [Sparkline](sparkline.md) shows a single series and a
   host-written accessible summary. Its Showcase page pairs Stats and
   DataTable in a service dashboard. Bar, donut, gauge and calendar heatmap
   charts can follow the needs of DutchyDash.
   [BackgroundTasks](background-tasks.md) lists running and failed work
   and returns cancel and retry requests. The Export workspace
   composes it with StatusBar and Activity. **Calendar** exposes a month
   grid with event markers and range selection over the date math already
   behind DatePicker.

**Prototype before scheduling:** a **TitleBar** for frameless eframe windows
with a drag region, square window controls and a brand slot. It depends on
viewport commands for dragging, minimizing, maximizing and closing, behaves
differently on each desktop platform (macOS keeps native window buttons), and
is a no-op on the web. Verify it per platform before committing to a release.

## Example applications

DutchyMail will demonstrate the workbench milestone and DutchyDash the
dashboards milestone; see [example applications](example-applications.md).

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
- General popovers and richer image zoom/pan can reuse existing overlay/media
  foundations. They are distinct from navigation/routing and file transport,
  which remain application concerns.
- Select: optional leading icons and shared trailing-slot spacing for sort and
  filter triggers.

Each milestone includes a compelling showcase, accessible names and keyboard
behavior, disabled/read-only handling, state stability, clipping, multiple
themes/scales and useful documentation. Keep runtime dependencies small and
implement focused primitives in repository-owned modules.
