# dutchy-markdown-editor

Native Rust prototype for Dutchy 2.2 / egui 0.38. Run with Rust 1.100.1 or later.

    cargo run --locked -p dutchy-markdown-editor --example notebook

Choose Edit block, type, then Done to refresh the parsed structure. Edit source allows selections across blocks. The sample is synthetic and discarded on close. It never opens a database or launches links.

## Host contract

Keep a separate editor for each open document, with a unique, stable ID. Install Dutchy fonts and theme once in the application. Render inside a host scroll area.

```rust
let result = self.editor.show(ui, &mut self.markdown);
if result.changed {
    self.dirty = true;
}
for link in result.links {
    self.request_navigation(link.href);
}
```

The host owns storage, save ordering, navigation and clipboard policy. External replacements reset block editing. Markdown is patched by UTF-8 byte range without serializing an AST. Block boundaries stay fixed while typing. The widget retains a snapshot to detect external replacements and scans it each frame.

## Scope

This prototype uses explicit edit buttons. Selection and undo are local to the current editing session. Use source mode for separators, reference definitions and changes across blocks. Per-block rendering can lose cross-block references. Images are disabled. Tasks and tables are edited as Markdown. No virtual scrolling, collaborative merging, slash menu or note picker yet. Verify IME, accessibility, large documents and clipboard behavior on macOS before considering a migration.

## Repository integration

This workspace crate depends on Dutchy with Markdown enabled. Run cargo run --example showcase from the workspace root and select Markdown Editor. Applications can depend directly on this crate by path.

The bundled body font lacks some glyphs, including 終. Text is preserved but unsupported glyphs may display as boxes. Install host fallback fonts for multilingual use.
