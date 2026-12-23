# Changelog

## 3.1.5 — 2026-12-23

No library change.

- The docs.rs reference now covers all features, including the `url-images`
  and `png-export` APIs.
- Clippy's built-in lints replace a Python script in checking that public types
  can grow in a minor release.
- CI checks API compatibility with cargo-semver-checks 0.52.0.

## 3.1.4 — 2026-12-23

No library change.

- The README lists every shipped component and has current screenshots. The
  guides give the correct ehttp version and required dependencies, the index
  links the Chips guide, and the roadmap covers only open work.

## 3.1.3 — 2026-12-23

No library change.

- The Showcase is now a workspace crate. Run it from a checkout with
  `cargo run -p dutchy-showcase --all-features`.
- The quality gate tests the library without Markdown again. Since 2.2.0 those
  tests had been built with Markdown on (DS-176).
- CI lints workflows and shell scripts, checks dependencies for security
  advisories, caches dependency builds and installs its tools from
  checksum-verified release binaries.

## 3.1.2 — 2026-12-23

### Fixed

- Markdown list selections now span block quotes. Copy and cut keep
  quote markers, and edits renumber surviving siblings at each depth
  while preserving nested items and continuation lines (DS-170).
- Markdown task checkboxes keep their syntax hidden during selection
  and undo. Up and Down now skip the task prefix when moving onto
  a checkbox in live view (DS-175).
- Enter uses the list index for nested items and selections in large
  Markdown notes. Replacing selected letters with a newline can also
  reuse the surrounding formatting (DS-174).
- Enter in large mixed Markdown notes reuses the parse for simple word
  splits and renumbers plain ordered labels using cached siblings (DS-173).
- Enter reuses unchanged offscreen rows in large mixed Markdown notes.
  Select All avoids copying their glyph buffers for highlighting (DS-172).
- Large Markdown notes reuse the shared parse for caret movement and
  edits within words. Offscreen tasks in those notes stay available to
  keyboard and accessibility users without full layout (DS-169).
- Markdown editor opening and resize now defer offscreen layout for
  oversized paragraphs, fences, lists and tables in mixed notes (DS-168).
- Text fields, selectable labels, Markdown and code blocks now separate
  ligatures such as `—>` for selection while retaining kerning on either
  side of the join (DS-167).
- Local and CI release checks now reject a SemVer baseline from a
  different major before Cargo can skip the API checks (DS-166).
- Extreme trackpad scrolling no longer leaves the Showcase content pane
  blank when a gesture ends without a release event (DS-165).
- Markdown task checkbox toggles and subsequent typing now undo and
  redo as separate edits, even when the editor was unfocused (DS-164).
- Markdown notes consisting of one large paragraph or code block now
  defer offscreen layout on opening and resize (DS-163).
- Markdown editor jumps to unseen sections shape smaller groups and
  reuse the existing block index while scrolling (DS-162).
- Markdown scrolling keeps the thumb steady as offscreen sections are
  measured, within the available margin of the estimates (DS-161).
- Large Markdown notes can display the first screen before indexing the
  full document. The Showcase defers offscreen word counts (DS-160).
- Markdown editor defers offscreen layout when opening and resizing large
  notes, keeps the visible paragraph in view during reflow, and reuses
  unchanged blocks while editing. Painting follows the viewport and font
  changes invalidate cached rows (DS-150).
- Markdown editor list commands now handle quoted lists, unindented
  continuations and multiple paragraphs. Promoting an empty item keeps
  nested lists attached and numbered correctly (DS-151).

## 3.1.1 — 2026-12-21

No library change. Replaces 3.1.0, which is yanked.

- Publish only what a host developer uses: the library, fonts with their
  licence notices, and the user guides. The Issues Ledger, README images,
  the development guide, AGENTS.md and lint configuration stay in the
  repository (DS-159). The archive drops from 510 to 348 files.
- Compare the SemVer gate against a published 3.x release instead of 1.1.0,
  so it checks changes within 3.x (DS-158).

## 3.1.0 — 2026-12-21

### Added

- `fonts::layout_editable` lays out text for an editable field with one glyph
  for each ASCII character. Use it in a custom `TextEdit::layouter`.
- `MarkdownLink::new` builds a navigation request from a parsed link without
  opening it.

### Fixed

- The caret and the selection in `Input`, `Textarea`, `NumberInput`,
  `DatePicker`, `TimePicker` and the controls built on them follow single
  characters where the font draws a ligature such as `->` (DS-157).

### Visual

- Text fields no longer draw a ligature in a word that would form one. Labels
  and code blocks keep their ligatures.

### Markdown editor companion

The unpublished `dutchy-markdown-editor` prototype now requires Dutchy 3.1.

- Replace block editing with one continuous document. Live view and source
  view share the selection and the undo history.
- Add list editing: Enter continues an item, Tab and Shift+Tab change its
  level, Alt+Up and Alt+Down move it, and a selection across items is cut,
  pasted, deleted or replaced as whole items. Numbered lists renumber.
- Add a keyboard shortcut reference, shown in the Showcase.
- Keep the last projection between frames instead of parsing the document
  every frame (DS-150). Typing still parses the whole document.
- Fix a task box click moving the caret into the hidden marker (DS-145),
  Italic removing Bold and both stranding delimiters over several spans
  (DS-146, DS-155), setext headings that start with `#` losing characters
  (DS-147), and a selection colouring ligatures as one glyph (DS-156).
- Fix list edits: items that change level or are pasted adopt the marker of
  the list they join (DS-148), Enter over a selection keeps the marker
  (DS-149), a split under a wider number keeps its children (DS-153), and
  promoting a tab-indented item after a nested list no longer panics (DS-154).
- Known issue: a background accessibility click to the right of the last line
  can abort the app when the text ends with a newline (DS-144, upstream
  AccessKit).

## 3.0.0 — 2026-12-18

### Dependencies

- Raise the minimum egui, eframe and egui_kittest versions to 0.38.1 across
  the workspace and refresh compatible transitive dependencies (PRs #7–#9).
  Dutchy treats every egui upgrade as a major release because it re-exports
  egui. Hosts pinned to exactly 0.38.0 should update their pins or use
  `dutchy_egui::egui`. The minimum Rust version remains 1.100.1.

## 2.2.0 — 2026-12-16

- Add the optional workspace companion `dutchy-markdown-editor` and a Markdown Editor Showcase page for block and source editing (DS-143). The companion is an unpublished prototype.

## 2.1.0 — 2026-12-10

### Breaking changes

- Raise the minimum Rust version to 1.100.1 and use the same toolchain for
  local development and CI (DS-142). Update your Rust toolchain or use
  Dutchy 2.0 with an older compiler.

### Dependencies

- Update URL images and the DutchyAgent example to ehttp 0.8 while retaining
  the ring provider for native HTTPS (DS-141).
- Update the examples' serde_json dependency to 1.0.157 for its security
  fixes and refresh the yanked Serde lockfile entries (DS-141).

## 2.0.0 — 2026-12-03

### Breaking changes

- Upgrade to egui 0.38 (DS-140). Use the `dutchy_egui::egui` re-export or
  upgrade your direct egui dependency to 0.38 so the types match. The minimum
  Rust version stays 1.95.
- Migrate direct `ColorImage` field access to `resolution()`, `pixels()`,
  or `pixels_mut()`. Set the native inline-code background with
  `Visuals::code.bg_color`.

### Visual

- Markdown link underlines now sit directly under the text, and
  inline code backgrounds end at the font instead of the line height, as egui
  0.38 measures text decorations from the font.
- Keep egui 0.38's new inline-code style square and flat under every Dutchy
  theme, in the Dutchy muted color.

## 1.16.0 — 2026-11-29

- Add Sparkline for a single host-owned series with an accessible summary.
  The Showcase dashboard pairs it with Stats and DataTable (DS-139).

## 1.15.0 — 2026-11-29

- Add opt-in accessible heading levels to `Text`, independent of typography
  (DS-138).
- Keep Popover open when a list or menu from its content is clicked.
  Clicks on unrelated floating panels dismiss Popover, and Escape closes
  child popups first, including popups with host-owned open state. A child
  popup that stays open after Escape does not hold the key: Popover closes
  on the next frame, and an Escape pressed on that frame reaches the
  enclosing Modal, Drawer or host (DS-137).

## 1.14.0 — 2026-11-27

- Add DescriptionList with aligned, wrapping metadata rows, a stacked
  narrow layout, and optional keyed copy actions (DS-132).
- Add Activity with keyed events, square tone markers, and an optional
  connected timeline (DS-133).
- Add ThemePicker with accent swatches, light and dark appearance, and
  reduced-motion requests. DutchyAgent uses it in settings (DS-134).
- Segmented options are children of their named radio group in the
  accessibility tree (DS-134).
- Add Popover for anchored controls with viewport fitting and typed
  dismissal. Showcase uses it for artwork filters (DS-135).
- Add BackgroundTasks for running and failed jobs with keyed Cancel and
  Retry requests. The Export workspace demonstrates the lifecycle (DS-136).

## 1.13.0 — 2026-11-27

- Add confirm, alert, and prompt dialog presets with typed outcomes,
  keyboard actions, and optional exact-text confirmation (DS-131).
- Modal, Drawer, Lightbox and the dialog presets return focus after Enter
  and Space are released and their final presses have cleared (DS-131).

## 1.12.0 — 2026-11-27

- Add Combobox: a free-text field with fuzzy-ranked suggestions. Enter
  commits the text as typed unless the user moved to a suggestion, and the
  list hides when nothing matches (DS-129).
- Add OptionTileGroup and Sidebar, plus an optional split layout for Modal
  and a resize grip for Textarea. Try them on Showcase's Export workspace
  page. Option tiles and resizable textareas scroll into view when they
  receive keyboard focus (DS-130).

## 1.11.0 — 2026-11-12

- Add RangeSlider: a low and a high value on the Slider rail, with handles
  that meet but never cross, a minimum separation, per-handle keyboard and
  accessibility support and a host-formatted label (DS-128).
- RangeSlider keeps both handles in one accessible group, reports clamping
  as a change, and rejects disabled or non-finite assistive edits. Focus and
  fill follow descending and single-value ranges. The value label moves
  below the rail in narrow layouts (DS-128).
- Visual: a Slider's value label starts 12 points after the rail instead of
  20, so a labelled Slider no longer runs 8 points past its width (DS-128).
- Use crates.io installation commands in the quick start and guides, and
  clarify that Showcase runs from a repository checkout.

## 1.10.1 — 2026-11-11

- Show MultiSelect Chips below the query, so choosing an option no longer
  moves the query and the open results under the pointer (DS-127).

## 1.10.0 — 2026-11-11

- Add MultiSelect with fuzzy search and removable Chips for host-owned
  selection. Showcase uses it to filter assets by media type (DS-126).

## 1.9.0 — 2026-11-11

- Add `fuzzy_match`, a repository-owned fuzzy scorer that returns a score and
  matched ranges, and `Text::highlight` to draw those ranges in bold (DS-124).
- Behavior: CommandPalette and SearchableSelect match abbreviations, list the
  best match first and mark matched glyphs. They used to filter substrings in
  host order; a blank query still lists the host order (DS-124).
- DutchyMail search ranks fuzzy matches on sender and subject and marks them.
- Dim and block the whole window behind a Modal. The backdrop stopped 16
  points short of every window edge, and clicks in that band reached the
  host (DS-125).
- Check Ubuntu mirror DNS before package setup and limit APT retries and timeouts.

## 1.8.0 — 2026-11-11

- Add TagInput with keyed Chips, keyboard entry and removal, and a Showcase
  demo that validates host-owned project tags (DS-123).

## 1.7.0 — 2026-11-11

- Add FilterChipGroup with keyed selection requests and a Showcase demo that
  combines media type and collection filters (DS-122).

## 1.6.0 — 2026-11-11

- Add square Chip controls with host-owned toggle and remove requests, and a
  Showcase page for filtering documents and removing tags (DS-121).

## 1.5.0 — 2026-11-11

- Add PathInput with typed file, folder and save requests and host-owned
  browsing. Showcase demonstrates all three modes with native dialogs (DS-120).
- Block queued paste when a focused editor becomes disabled and suppress false
  paste change reports on read-only editors (DS-120).

## 1.4.3 — 2026-11-11

- Add an optional bundled Phosphor icon subset for DutchyMail's Toolbar
  with the existing icons as fallback. Use an icon button for Archive
  with either icon pack (DS-119).

## 1.4.2 — 2026-11-11

- Add DutchyMail's MenuBar and message context menus, sharing a command
  registry with the Toolbar and shortcuts (DS-118).

## 1.4.1 — 2026-11-11

- Use a single-select List for Showcase desktop navigation and reveal the
  focused DutchyTodo task when keyboard navigation or sorting moves it (DS-115).
- Sketch DutchyMail: a three-pane mail client over 2,400 fictional messages
  with a folder TreeView, Avatar rows, a Markdown reader, compose, Toast undo
  and a StatusBar sync segment (DS-116).
- Clear DutchyMail selection when search has no matches and keep older Undo
  actions from overriding later moves (DS-117).

## 1.4.0 — 2026-11-10

- Add InlineEdit with host-owned drafts, explicit rename requests and cancellation,
  native editing and a workspace/notebook rename showcase (DS-111).
- Add StatusBar: keyed text, label/value and shortcut-hint segments with icons,
  tone markers and inline progress, priority overflow with hidden-key reporting,
  clickable and live segments, and a mailbox sync showcase (DS-112).
- Add Avatar: square initials or a cover-cropped image with initials as the
  fallback, four sizes and fills, and a described presence marker, with a
  people directory showcase (DS-113).
- Keep InlineEdit opening gestures from submitting or discarding drafts, and
  keep overflowing StatusBar segments bounded and on one line (DS-114).
- Remove the crate version from the DutchyTodo and Showcase headers.

## 1.3.0 — 2026-11-10

- Add host-owned SplitPane sizes, bounded nested panes, minimum constraints and
  keyboard/assistive resizing, with a notebook and live-preview showcase (DS-110).
- Keep requested pane heights on scrolling pages and divider focus when using
  cross-axis arrows; cover rest, hover and focus across themes and scales.
- Refresh the DutchyTodo header baselines for the package version.

## 1.2.0 — 2026-11-10

- Add keyed List with host-owned selection and focus, modifier ranges, type-ahead,
  list box accessibility, fixed-height virtualization, elided labels and host
  empty text; replace the separate VirtualList plan and add a 10,000-row
  showcase (DS-107).
- Make text composed into List rows leave clicks to the row, and check every
  showcase page for selectable text over a clickable control (DS-108).
- Add TreeView over the List row engine with keyed expansion, hierarchical
  accessibility and Left/Right navigation, plus a 10,000-document showcase
  (DS-109).
- Refresh the DutchyTodo header baselines for the package version.

## 1.1.1 — 2026-11-10

- Add an all-features SemVer gate against published 1.1.0, shared by local
  qualification and CI using pinned cargo-semver-checks 0.51.0 (DS-106).
- Refresh the DutchyTodo header baselines for the package version.

## 1.1.0 — 2026-11-10

Prepared as the first crates.io release; registry publication is separate.
From here on Dutchy follows the
[versioning policy](docs/versioning.md): it stays on 1.x, and egui upgrades
are major releases.

### Breaking changes

Public types that are expected to grow are now `#[non_exhaustive]`: 66 enums
and 43 structs with only public fields. The
[versioning policy](docs/versioning.md) lists the types that stay exhaustive.
New variants and fields on the others are minor releases from now on (DS-105). Code written against
the `v1.0.29` and `v1.0.30` tags migrates as follows:

- Build `OverlayOptions` and `UrlImageOptions` from `default()` with the new
  chainable setters. `OverlayOptions { return_focus, ..Default::default() }`
  becomes `OverlayOptions::default().return_focus(return_focus)`.
- Build `ScribbleExportOptions` with `ScribbleExportOptions::new(scale)` and
  `.background(color)`, and highlighter spans with `CodeSpan::new(range, color)`.
- Start a `SearchState` from `default()` and assign `open` and `query`.
- Add a wildcard arm to a `match` on a marked enum, such as `Accent`,
  `ToastPosition` or `ToolbarEvent`.
- `Icon::ALL`, `Accent::ALL` and the `ALL` lists of `AlertVariant`,
  `BadgeVariant`, `ButtonVariant`, `CardVariant`, `ProgressVariant` and
  `StatVariant` are slices: loop with `for &item in Icon::ALL`.
- Response and report structs such as `ToastsResponse` and `MarkdownLink` can
  no longer be built, or destructured without `..`. Reading fields is unchanged.

### Other changes

- Add `scripts/check_api.py` to the quality gate. It fails when a public enum,
  or a struct with only public fields, is neither non-exhaustive nor on the
  keep list (DS-105).
- Keep the documentation lean: remove the per-change verification reports and
  finished plans. Guides state their limits, ledger entries state their
  evidence briefly, and the coverage matrix and roadmap drop release history.
- Refresh the DutchyTodo header baselines for the package version.

## 1.0.30 — 2026-11-09

- Add DutchyAgent: an offline scripted chat example with streaming, Stop/Retry,
  independent conversations and Markdown/CodeBlock integration (DS-099).
- Load local model settings from ignored `.env` files; exclude env files from
  crate archives.
- Connect DutchyAgent to OpenAI Responses using the configured key, model and
  reasoning effort, with bounded streaming, reported usage and explicit Offline
  mock selection. Add example-only HTTP/JSON dependencies and loopback tests (DS-100).
- Refine DutchyAgent's responsive header and left-align conversation names;
  add padded Button text alignment while retaining centered defaults (DS-101).
- Keep tests, image baselines and examples out of the published crate: the
  package drops from 11.5 MiB to 1.7 MiB compressed, under the crates.io
  upload limit; examples remain in the repository (DS-102).
- Center `Text` in wrapping horizontal rows the way egui centers its own labels;
  it previously sat at the bottom of the row. This also corrects the DutchyTodo
  header and the media viewer's image counter (DS-104).
- Fix DutchyAgent review findings: keep the typed draft when sending the sample,
  return focus correctly after the settings shortcut, expose selected and running
  sidebar rows, drop the empty row above reply errors and keep the running hint
  whole. Replace the 90-second total body timeout with a 5-minute idle watchdog,
  name connection failures accurately, scale the output limit with effort and
  report incomplete replies by cause in both modes (DS-103).
- Refresh the DutchyTodo header baselines for the package version.

## 1.0.29 — 2026-11-09

- Adopt Ubuntu 26.04 for the Linux CI quality job from Renovate PR #4
  (DS-098). Keep the macOS/Windows feature checks and qualification matrix.
- Register the verified runner label for actionlint 1.7.12.
- Refresh the DutchyTodo header baselines for the package version.

## 1.0.28 — 2026-11-09

- Add host-owned CommandRegistry with typed requests, scoped/conflict-aware
  shortcut dispatch and shared menu/toolbar hints (DS-087).
- Add SplitButton and KeyRecorder with native keyboard behavior (DS-088/089).
- Search nested command leaves with stable keyed paths and breadcrumbs (DS-090).
- Connect Todo and Canal Studio to shared commands and editable bindings (DS-091).
- Add CI and reusable full qualification/package inspection scripts (DS-092).
- Review fixes: focused controls keep bare activation keys and the recorder
  needs a modifier for them; macOS Control stays in chords and matching is
  exact; split buttons fade without a seam and keep focused chevrons; Linux
  snapshots get a bounded allowance; roadmap and coverage updated (DS-093–DS-097).

## 1.0.27 — 2026-11-09

- In DutchyTodo, invalidate old Undo requests and transient record bindings
  when import or undo-import replaces the store (DS-085).
- Reject overflowing imported IDs with line-numbered errors, preserve drafts
  when IDs are exhausted, and recover from failed file workers (DS-086).

## 1.0.26 — 2026-11-09

- Add controlled checked menu actions and typed MenuEvent requests, nested
  submenus, a host-controlled in-window MenuBar and Toolbar menu buttons (DS-073).
- Share command trees across menu bars, dropdowns and toolbars with stable keys,
  accessible checked/expanded states, nested keyboard dismissal, Tab exit,
  viewport-aware popup placement and a connected Canal Studio showcase.
- Route menu Tab exits using key-event modifiers, preserve host Tab shortcuts,
  and return one submenu level on immediate Escape (DS-074).
- Connect cascade borders, fit child widths to content, keep open ancestors
  visually quiet and give pointer/keyboard input one active target (DS-075).
- Keep following content fixed when menus open: attaching Dropdown to an
  existing MenuBar/Toolbar/context target no longer allocates an empty row (DS-076).
- Move Tab past menus attached to existing buttons, keep the keyboard-focused
  row visible while the pointer owns the highlight, and keep the open menu when
  it is a menu bar's only enabled entry (DS-081 to DS-083).
- Let Escape release focus from closed menu triggers as on other widgets,
  register menu-bar entries once with their menu-item role, and cover Up
  opening, icon-only menu buttons and diagonal pointer paths (DS-084).
- Add the DutchyTodo example application and shared example scaffolding
  (`examples/support`): keyed tasks, Drawer editing, filters, search, Toast
  undo, full keyboard flow and tab-separated import/export, run as Cargo
  example tests (DS-077).
- Disable egui's scroll-edge fade gradient in the shared theme style so clipped
  content keeps a flat fill in every Dutchy scroll area (DS-078).
- Documentation: rewrite the component roadmap around the next milestones,
  plan the example applications, rejoin the Markdown and CodeBlock rows to the
  coverage matrix (DS-079), restore the upstream line endings of the Display
  font licence (DS-080), and record the independent review of the menu work
  and the 1.0.26 release qualification.

## 1.0.25 — 2026-11-08

- Documentation: state that the actions, Markdown and CodeBlock work shipped in
  1.0.24, normalise ledger statuses DS-045 to DS-061 to the release that carried
  each fix, align the Markdown showcase kicker with the other native additions,
  ignore IDE settings, and record the independent post-push verification of
  1.0.24 (DS-072).

## 1.0.24 — 2026-11-08

- Reserve MediaCard title allocation independently of host alignment and keep
  Secondary toggle states visible with a pressed edge (DS-067/068).
- Correct README API/dependency claims and clarify historical verification
  records (DS-069).
- Integrate Markdown and CodeBlock from `684a840`, reconcile feature flags and
  ticket numbering, and retain current package exclusions. Preserve nested
  emphasis, enforce the documented native link schemes, and fix document
  composition, code wrapping and inverse-surface ink (DS-070/071).
- Add IconButton, controlled ToggleButton and typed Toolbar with original vector
  icons, host painters, native keyboard focus, overflow and showcase pages (DS-062).
- Keep wrapped copy ragged: `ResponsiveGrid` cells no longer justify their
  children, and `Text` and MediaCard titles/descriptions ignore host-justified
  layouts such as `ui.columns` (DS-063).
- Keep toggle states distinguishable while hovered: unpressed Outline toggles
  hover with the muted fill and their stroke; pressed toggles keep the tinted
  inverse fill instead of the accent (DS-064).
- Showcase: each page keeps its own scroll offset so a newly opened page starts
  at the top, and the port-addition pages share the "Native additions" kicker
  (DS-065).
- MediaCard titles wrap at the width reserved beside the direction arrow instead
  of running under it at narrow widths (DS-066).
- Rewrite the README as a developer landing page: value proposition, showcase
  screenshots for light and dark mode, grouped component overview, Cargo feature
  table and the existing documentation links.

## 1.0.23 — 2026-11-08

- Add MediaCard and SearchInput compositions with host-owned
  state, independent native actions and an artwork-browser showcase (DS-059/060).
- Root-anchor the package allowlist so nested video files sharing names such as
  AGENTS.md are excluded from crate archives (DS-058).
- Reduce README to setup, showcase and documentation links; move detailed
  setup/development guidance into docs (DS-061).

## 1.0.22 — 2026-11-08

- Add a native Dutchy `ColorPicker`: named palettes, hex entry, RGB and optional
  alpha sliders/number inputs, transparency previews, copy, read-only/disabled
  states and accessible keyboard-operated popups over host-owned colors.
- Add a color-picker showcase and a Rust-focused component roadmap beyond the
  web inventory (DS-056).
- Increase the color-picker arrow's trailing inset to 16 points and reserve its
  text gap; record the card, dropdown and search references (DS-057).

## 1.0.21 — 2026-11-07

- Upgrade the showcase-only native file-dialog dependency `rfd` from 0.17.2
  to 0.18.0 through Renovate PR #2. Refresh its lockfile entries and current
  documentation; the library adds no runtime dependency (DS-055).
- Ignore local demo-video work under `/media/`.

## 1.0.20 — 2026-11-07

- Form primitives: `Switch` (sliding square thumb, Switch role), `Kbd` key
  chips, `Segmented` exclusive choice (radio semantics, roving Left/Right),
  `Slider` over egui's slider with Dutchy rail and square handle, `NumberInput`
  with square step buttons, Up/Down stepping and SpinButton semantics,
  `DatePicker` with ISO text, caret-segment stepping and a keyboard-navigable
  month grid, and `TimePicker` with wrapping segment steps.
- `calendar::Date` and `calendar::Time` values with civil arithmetic and strict
  ISO parsing; no calendar dependency. Hosts supply `today`.
- Showcase "Form controls" page; primitives baselines in light, dark and green
  at 1x, 1.5x and 2x plus the open calendar.
- Single-line `Input` and `TimePicker` rows are vertically centered in their
  frame; textareas stay top-aligned (DS-047). The date picker's calendar
  hangs below the whole field, aligned with its start (DS-048).
- Follow-up verification fixes disabled typed-field stepping and calendar
  dismissal, preserves slider focus when siblings change, bounds calendar
  keyboard navigation and defers entry focus until after sizing, guards extreme
  numeric/date/time arithmetic, and restores visible month arrows
  (DS-049–DS-053).
- Enable Renovate dependency proposals through the reviewed onboarding
  configuration, with automatic merging explicitly disabled (PR #1, DS-054).

## 1.0.19 — 2026-11-07

- Opt-in Scribble pointer smoothing: `Scribble::smoothing` with tokenized
  `ScribbleSmoothing::{Off, Light, Regular, Strong}` levels. A distance-based
  pulled-string stabilizer, a midpoint quadratic B-spline fit and bounded
  simplification are baked into committed points, so history and SVG/raster/PNG
  exports are unchanged polylines. The live stroke draws the same curve; keyboard
  strokes stay exact. `ScribbleSmoothing::smooth` exposes the pipeline to hosts.
  The default stays `Off`; the showcase adds a "Smooth pointer strokes" toggle
  (DS-046).

## 1.0.18 — 2026-11-07

- The showcase sidebar reveals page buttons when keyboard or assistive focus
  arrives, while preserving manual scrolling with retained focus (DS-045).
- The tables guide links the implemented media, file-selection and Scribble
  guides instead of calling them future work (DS-041).

## 1.0.17 — 2026-11-07

- Delft Blue (hsl 221 83% 53%) and Emerald Green (hsl 160 84% 31%) accents,
  additions of this port recorded in the reference; `Accent::ALL` lists the
  five presets for theme pickers; Blue/light 1.5x and Green/dark 2x baselines.
- The showcase navigation leads with Overview, Typography and Tokens, then the
  component pages sorted by name; the switcher offers all five accents. The
  sidebar pins its foundation footer and scrolls the page list above it.

## 1.0.16 — 2026-11-07

- Focused file-row actions, image expand/retry controls, toast controls and
  table cells reveal once (focus arrival or layout move) and never pull a
  scroll area back; the table body ignores focus inside its sticky header.
- Field, checkbox and radio labels follow inverse card and banner text colors;
  editors and select triggers keep foreground text on their light fill.
- Duplicate table row keys receive occurrence salts instead of looping
  repaints; row height measurements are evicted when rows leave the view.
- The command palette and overlays stop repainting while another modal is on
  top; overlays enter once they are the topmost modal.
- Accessible names keep the host's casing for buttons, tabs, accordions,
  breadcrumbs, badges, headings, field labels and uppercase text.
- The theme style is installed for both egui themes, so preference changes no
  longer drop native widgets to egui defaults; six baselines refreshed.
- Spaced galleries paint nothing between tiles and border each tile; source
  credits use wider tracking; gallery expand controls use the live 70 % fill;
  URL image decoding reports a codec panic as a failure instead of hanging.
- Toast entrance fades follow the queue's guarded clock; file sizes round
  before choosing a unit; a capped Scribble gesture commits its points; the
  drop zone and file rows follow the live component.
- Field, progress, card, skeleton and empty-state gaps render as documented
  with item spacing absorbed; card footers use a one-point border divider and
  card titles drop heading tracking.
- Tooltips follow the live stylesheet: 12/6 padding, 256-point text width
  within the viewport minus 32, 0.02 em letter spacing.
- Tinted alerts keep foreground titles and muted messages, status glyphs are
  circle-backed, and the resting dismiss glyph is muted.
- Bordered accordion headers use wide tracking, the accent edge lights over
  the open body, arrows lock on focused tab close buttons, and text, IME and
  clipboard events restore the keyboard focus cue.
- Table headers use the bold body face with wider tracking, muted headers keep
  foreground text, and sort glyphs follow the live double arrow.
- Compact pagination summaries bold their numbers, page numbers rest on the
  foreground, collapsed breadcrumb buttons rest on the border color, and
  compact stat labels are bold with a 6-point trend gap.
- Ledger verification audit (DS-028) with entries DS-027 to DS-044; DS-003 and
  DS-027 closed as design decisions (source status and accent colors kept, host
  palette overrides for stricter ratios); DS-029, DS-030, DS-033 to DS-036 and
  DS-039 to DS-044 resolved or resolved for their defects; baselines refreshed.

## 1.0.15 — 2026-11-07

- Scribble canvas with ordered primary-pointer capture, dots, keyboard drawing,
  fixed paper/ink tokens, per-stroke brushes, read-only/disabled and lifecycle guards.
- Host-owned bounded vector data and undoable clear/undo/redo; immutable snapshots
  support background export without retaining UI controls or draft gestures.
- Static SVG and bounded CPU raster export with transparency/paper backgrounds;
  independent optional `png-export` reuses image 0.25.10 for RGBA PNG bytes.
- Manual scrolling no longer snaps to a focused canvas/toolbar; keyboard reveal
  remains available, keyboard drafts survive layout changes, and read-only empty
  views use an accurate hint.
- Native arrow-focus retention with Tab/Escape exit, and picker focus restoration
  after export controls re-enable, preserving intervening focus changes.
- Drawing/history, async preview and native SVG/PNG Save As showcase; model,
  interaction, export, host-workflow and theme/scale/narrow rendering checks.
  Completes the core advanced inventory with broader parity limitations explicit.

## 1.0.14 — 2026-11-06

- Dashed and compact file selection surfaces, native keyboard browse requests,
  lazy egui 0.37 drop handles, spatial/modal/disabled guards and one claim per frame.
- Pure metadata policies for extension/MIME alternatives, byte-size boundaries,
  unknown sizes and retained-count limits, shared by picker/drop batches.
- Keyed file rows with sizes, ready/determinate/indeterminate/complete/error states,
  independent remove/cancel/retry actions, hover feedback and removal focus return.
- Native picker and background metadata showcase using development-only rfd 0.17.2;
  clearly labelled local transfer simulation, retained host state and retry flows.
- Theme/scale, narrow-layout, drop routing, keyboard/focus and host-workflow tests.
  Runtime dependencies are unchanged. Added the post-push cleanup convention.

## 1.0.13 — 2026-11-06

- Bordered images on native egui sources with explicit aspect/contain/cover,
  caption/source typography, named loading/error states and expand/retry controls.
- Keyed responsive galleries with joined/spaced tiles, stable identities,
  disabled items, empty guidance and host-owned opening requests.
- Fullscreen in-app lightboxes with native modality, keyed host selection,
  enabled-item navigation, optional wrapping, constrained captions and focus return.
- Images/Galleries/Lightboxes showcase pages using original raster illustrations;
  loader, interaction, fitting, pixel, host-workflow and theme/scale verification.
- Pending images show a named square spinner and loading label, respecting
  reduced motion, clipping and completion without moving the image box.
- Optional `url-images`: asynchronous HTTP(S) PNG/JPEG loading, bounded streamed
  bodies/decoded pixels/concurrency/cache, explicit retry and safe stale requests.
  Adds optional ehttp 0.7.3 and image 0.25.10; default dependencies stay unchanged.
- Picsum source switch and reload across media demo pages, photographer credits,
  deterministic HTTP integration tests, and native live-provider verification.

## 1.0.12 — 2026-11-06

- Start advanced components with keyed `DataTable` composition, custom native
  cells, fixed/flexible widths, alignment, sticky headers and two-axis scrolling.
- Host-owned typed sort and current-view selection requests, disabled records,
  stable editor identity and explicit focus return after row/column removal.
- Muted/inverse/plain headers, compact density, striped/hover/selected rows,
  named busy skeletons, constrained empty guidance and semantic table metadata.
- Vertically centered header/body content, including mixed native controls and
  wrapped cells; keyed natural-height measurements preserve stable reflow.
- Data Tables showcase with host search, numeric sorting, pagination, retained
  selection and independent actions; interaction, geometry and theme/scale checks.
  No new dependencies. Initial tables are nonvirtualized; hosts bound/page slices.

## 1.0.11 — 2026-11-06

- Application-owned toast queues with stable keys, replacement/removal, typed
  single-use action payloads, and manual/expiry dismissal events.
- Four corner stacks, four severities, solid/outlined treatments, native controls,
  live metadata, focus retention/return, and scrolling for narrow overflow.
- Visible-only lifetimes, pending FIFO slots, hover/focus/inactive/modal pause,
  persistent notifications, and reduced-motion-aware entrance fading.
- Host Undo/Retry showcase, timing/interaction regressions, and multi-theme/scale
  rendering; completes the core interaction milestone. No new dependencies.

## 1.0.10 — 2026-11-06

- Centered modals and full-height left/right overlay drawers with token widths,
  sharp borders, named titles, native input blocking, and optional divided footers.
- Host-owned visibility/content, configurable close/Escape/backdrop dismissal,
  initial focus and deferred return focus, including replacement targets.
- Viewport-constrained scrolling with a persistent header, native Tab traversal,
  popup-first Escape, and reduced-motion-aware drawer entrances.
- Wider confirmation with inline desktop actions, validated profile, and retained
  preference showcase flows;
  interaction/motion regressions and theme/scale baselines. No new dependencies.

## 1.0.9 — 2026-11-06

- Keyed, host-controlled stepper with horizontal, vertical, compact, and position-
  progress presentations; explicit not-started, current, and completed states.
- Adaptive columns, wrapped descriptions, compact scrolling, finite empty/single/
  unknown-key behavior, and optional native navigation requests.
- Accessible status/current-step metadata, stable identities, keyboard focus,
  and a validated host workflow with retained input and explicit submission.
- Interaction regressions and multi-theme/scale rendering. No new dependencies.

## 1.0.8 — 2026-11-06

- Keyed breadcrumbs with slash/chevron separators, decorative icon roots, a muted
  bar, wrapping labels, and host-controlled collapsed-ancestor menus.
- Numbered/ellipsis and compact pagination with typed page requests, current-page
  metadata, disabled endpoints, empty/invalid ranges, and bounded large counts.
- Native keyboard behavior, stable navigation identities, host-owned route/data
  examples, and multi-theme/scale rendering. No new dependencies.

## 1.0.7 — 2026-11-06

- Shared flat hover/pressed feedback and pointing cursors for alert/banner, tab,
  and removable-tag close controls; disabled controls retain their resting state.
- Alert dismissal uses a real 32x32-point target with equal 16-point top/right
  insets, correcting the zero-width blank button and misplaced visible glyph.
- Grouped menus with stable action IDs, shortcut hints, optional decorative icons,
  separators, disabled states, and destructive treatment.
- Anchored and context dropdowns with native constrained placement, scrolling,
  keyboard navigation, dismissal, and focus return/Tab exit.
- Searchable selection with separate host-owned query/selection, active-descendant
  accessibility, filtering, no-match feedback, and explicit commit results.
- Native modal command palette with optional Cmd/Ctrl+K, grouped results, input
  blocking, focus confinement, and deferred focus restoration after closing.
- Menus/Dropdowns showcase pages, host-action examples, interaction tests, and
  light/dark rendering at 1x/1.5x/2x. No new dependencies.

## 1.0.6 — 2026-11-06

- Controlled accordions with single/multiple expansion, accent-edge/bordered
  surfaces, wrapping headers, named regions, and native keyboard actions.
- Underline/segmented tabs with manual keyboard activation, roving focus,
  disabled items, stable panel scopes, and horizontal overflow.
- Independent close requests, Delete shortcut, focus after host removal, and an
  explicit focus destination when no tabs remain. The host retains all data.
- Selected tabs use their active underline/surface without an extra focus outline;
  unselected keyboard targets and close controls retain focus cues.
- Shared focus-visible behavior distinguishes pointer and keyboard input;
  accordion focus rings sit inside the header with all four edges visible.
- Accordions/Tabs showcase pages, focused interaction and motion checks, and
  light/dark rendering at 1x/1.5x/2x. No new dependencies.

## 1.0.5 — 2026-11-06

- Inverted text tooltips with four preferred sides, native constrained placement,
  hover/focus presentation, accessible descriptions, and Escape dismissal.
- Token-based Flex rows/columns, reverse directions, row wrapping, cross-axis
  alignment, centered containers, and keyed responsive grids.
- Tooltips/Layout showcase pages and a host-owned workspace settings/dashboard
  example; the existing form now uses responsive grid composition.
- Focus/reflow/interaction tests and light/dark rendering at 1x/1.5x/2x.
  No new dependencies; egui remains the sole direct runtime crate.

## 1.0.4 — 2026-11-06

- Host-formatted statistics, four surfaces, regular/small type scales, optional
  accent borders, detailed context, and responsive grid/compact layouts.
- Explicit trend direction and sentiment, visible text alternatives, and grouped
  accessibility names/values/context; no inferred arithmetic or formatting.
- Generic/search/table-body/dashboard empty states with decorative icons, wrapping
  guidance, independent native actions, disabled states, and optional announcements.
- Stats/Empty States showcase pages, host-controlled content replacement/focus,
  behavior tests, and multiple-scale/theme rendering. No new runtime dependencies.

## 1.0.3 — 2026-11-06

- Determinate/custom-range and indeterminate progress, three track heights, four
  fills, labels, percentages, stable IDs, and consistent sanitized accessibility ranges.
- Five skeleton shapes with counts/dimensions, one named busy group, and
  card/list/content/table placeholder compositions.
- Visible-only animation scheduling, explicit pause, reduced motion, and shared
  loading geometry/motion tokens. No additional runtime dependencies.
- Progress/Skeletons showcase pages, reserved-height content replacement example,
  range/accessibility/motion tests, and light/dark rendering at multiple scales.

## 1.0.2 — 2026-11-06

- Six card surfaces, four padding tiers, composable headings/descriptions/headers/
  footers, and explicitly named interactive cards with native keyboard behavior.
- Scoped surface foreground inheritance for Dutchy and native text; nested cards
  restore their own foreground and custom text colors remain explicit.
- Four alert severities, tinted alerts, solid banners, host-owned action/dismiss
  results, live metadata, and explicit focus restoration after dismissal.
- Cards/Alerts showcase pages, stable-ID and interaction tests, light/dark and
  multiple-scale rendering baselines. No additional runtime dependencies.

## 1.0.1 — 2026-11-06

- Application essentials, first step: form controls and field validation.
- Host-owned field values and validation state; shared control geometry and accessible feedback.
- Inputs/password, textarea with Unicode limits/counting, checkbox, radio group,
  typed select, field help/required/error/success/pending presentation.
- Change/blur/submit validation, pure required/email/number/length/custom rules,
  and opaque tickets that reject stale/cross-field async results.
- Interactive Forms showcase, light/dark render baselines, keyboard and lifecycle
  tests. No additional runtime dependencies.

## 1.0.0 — 2026-11-05

- Initial visual-proof library on egui 0.37.0.
- Shared warm palettes, light/dark themes, spacing, borders, control sizes, motion,
  and typography tokens.
- Bundled licensed static fonts, explicit font weights, and LayoutJob text builder.
- Five button variants, eight badge variants, and a visibility-aware square spinner.
- Native eframe showcase, interaction tests, rendering baselines, and package docs.
- Implementation plan, coverage matrix, project rules, and Issues Ledger.

Remaining component groups and source-palette limitations are documented in
`docs/coverage.md` and `docs/issues/`.
