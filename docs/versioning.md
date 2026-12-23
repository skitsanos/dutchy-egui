# Versioning policy

Dutchy follows [Cargo's Semantic Versioning rules](https://doc.rust-lang.org/cargo/reference/semver.html).
The compatibility promise starts with the first crates.io release, 1.1.0.
The Git tags `v1.0.29` and `v1.0.30` come before it, so 1.1.0 can break code
written against them. Its changelog lists those changes under "Breaking
changes" with a migration note. A Git dependency stays on its tag.

## What each number means

| Change | Release |
| --- | --- |
| Bug fixes, documentation, internal changes, rendering corrections toward the reference | Patch (1.0.31) |
| New components, methods or features; new variants or fields on `#[non_exhaustive]` types; a higher MSRV | Minor (1.1.0) |
| Anything that can stop host code compiling or change what it means: removed or renamed items, changed signatures, a new variant on an exhaustive enum, a removed derive or feature, an egui upgrade | Major (2.0.0) |

Every push to main advances at least the patch number. This table says which
number goes up.

## egui

Dutchy re-exports egui as `dutchy_egui::egui`, and its widgets take and return
egui types. A new egui release changes those types, so upgrading to it is a
major release even when Dutchy's own API stays the same. egui ships a few
releases a year, so expect a Dutchy major about as often.

| Dutchy | egui | MSRV |
| --- | --- | --- |
| 1.x | 0.37 | 1.95 |
| 2.0.x | 0.38 | 1.95 |
| 2.1.x–2.2.x | 0.38 | 1.100.1 |
| 3.0.x–3.1.x | 0.38.1 | 1.100.1 |

Hosts use `dutchy_egui::egui`, or depend on the same egui minor, so the types
match. The table records changes to egui and minimum Rust versions. Only the
newest major gets fixes.

## Rust version

Dutchy sets `rust-version` to the stable toolchain pinned in
`rust-toolchain.toml` and runs the full CI gate on that version. A standalone
increase is a minor release and is noted in the changelog. Cargo's MSRV-aware
resolver, the default for edition 2024 workspaces, can select an earlier Dutchy
release for hosts using an older compiler.

## Features

Adding a feature is a minor release. Removing a feature, or taking one out of
the defaults, is a major release. The current features are `bundled-fonts` and
`markdown` (on by default), `url-images` and `png-export`.

## Rendering and tokens

Dutchy is a design system, so pixels change between releases:

- A correction that brings a widget closer to the reference or fixes its layout,
  such as [DS-104](https://github.com/skitsanos/dutchy-egui/blob/main/docs/issues/DS-104.md), is a patch.
- A deliberate change to token values, default sizes or default variants is a
  minor release, with a "Visual" note in the changelog. It can move host
  layouts without stopping them compiling.
- Renaming or removing a token constant, or changing its type, is a major
  release.
- A change to default behavior that hosts rely on, such as focus return,
  dismissal or keyboard handling, is a major release unless it fixes a
  documented bug.

## Deprecation

An item to be removed gets `#[deprecated(since = "…", note = "use …")]` in a
minor release and is removed in the next major.

## Extensibility

Public enums, and structs whose fields are all public, are `#[non_exhaustive]`
so that new variants and fields are minor releases. Hosts build option structs
from `default()` or a constructor and chain setters, match marked enums with a
wildcard arm, and read response fields without building them. Structs with a
private field can already grow. The `ALL` lists are slices, so they can grow
too.

These types stay exhaustive:

| Type | Reason |
| --- | --- |
| `Mode` | Light or dark; a new mode would be a major design change anyway. |
| `TableSortDirection` | Hosts sort their own rows by matching it. |
| `Weekday`, `DateSegment`, `FlexDirection` | Complete sets; `FlexDirection` has all four CSS directions. |
| `ToolbarOrientation`, `TrendDirection`, `TrendSentiment` | Complete sets. |
| `AccordionState` | Single or multiple expansion, held and matched by hosts. |
| `TableSort`, `TableSelection` | Small pairs that hosts build; sorting by several columns would be a new type. |

`src/lib.rs` turns on Clippy's `exhaustive_enums` and `exhaustive_structs` lints,
so the quality gate fails on a type that is not marked. The types in this table
carry an `#[expect]` with the reason; the gate also fails when one of them gets
marked and no longer needs it. Keep the table and the attributes in step.

Within a major:

- a field added to a `Copy` struct (`Theme`, `Palette`, `ScribbleExportOptions`,
  `UrlImageOptions`) must itself be `Copy`, because dropping `Copy` is a major
  change;
- the function-pointer aliases `IconPainter`, `MenuIconPainter` and
  `BreadcrumbIconPainter`, and the `CodeHighlighter` alias, keep their
  signatures;
- adding a builder method is a minor release, while changing an existing
  method's argument types, including `impl Into<…>` bounds, is a major one.

## Release mechanics

- Every release is tagged `vX.Y.Z` on its commit on main.
- A release with breaking changes starts its changelog section with "Breaking
  changes" and a short migration note.
- CI runs `cargo-semver-checks` with all features against the published
  crates.io 3.1.1 baseline. The shared gate rejects a pin outside the root
  package’s major before running the checker, which would otherwise skip
  its lints. Move the explicit pin in `scripts/check_semver.py` to the first
  published release of each new major.
  The check catches accidental breaks in Dutchy's own API, not egui upgrades,
  which remain a manual call. The local command is part of `scripts/check.sh`;
  see [development](https://github.com/skitsanos/dutchy-egui/blob/main/docs/development.md) for the tool installation.
- Publishing to crates.io is a separate, authorized step after the quality
  gate.
