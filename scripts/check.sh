#!/usr/bin/env bash
# Install the tools listed in docs/development.md before running this gate.
set -euo pipefail
cargo fmt --all --check
python3 scripts/check_api.py
python3 -B scripts/test_semver.py
python3 scripts/check_semver.py
cargo test --locked --all-features
cargo test --locked -p dutchy-markdown-editor --all-features
cargo clippy --locked -p dutchy-markdown-editor --all-targets -- -D warnings
cargo test --locked --no-default-features
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo clippy --locked --all-targets --no-default-features -- -D warnings
# The markdown editor dev-dependency turns `markdown` on for tests and examples,
# so only a library build covers Dutchy without it (DS-176).
cargo clippy --locked --lib --no-default-features -- -D warnings
RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps --all-features
cargo check --locked --lib --all-features --target wasm32-unknown-unknown
cargo check --locked --lib --no-default-features --target wasm32-unknown-unknown
cargo check --locked --all-targets --no-default-features --features bundled-fonts
cargo test --locked --no-default-features --features bundled-fonts --test rendering --test code_block
cargo test --locked --no-default-features --features markdown --lib --test markdown --test markdown_links --test markdown_composition --test code_block
cargo build --locked --examples --all-features
cargo package --allow-dirty --locked --all-features
python3 scripts/check_package.py
