#!/usr/bin/env bash
# Without arguments, run the full gate. Otherwise run the named test suites of
# the library (both feature profiles), the markdown editor or the Showcase.
set -euo pipefail

repo=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../../.." && pwd -P)
cd "$repo"

unset UPDATE_SNAPSHOTS
export CARGO_INCREMENTAL="${CARGO_INCREMENTAL:-0}"
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-0}"

editor=dutchy-markdown-editor
showcase=dutchy-showcase
library_tests=()
editor_tests=()
showcase_tests=()
for suite in "$@"; do
    if [[ -f "crates/$editor/tests/$suite.rs" ]]; then
        editor_tests+=(--test "$suite")
    elif [[ -f "crates/$showcase/tests/$suite.rs" ]]; then
        showcase_tests+=(--test "$suite")
    else
        library_tests+=(--test "$suite")
    fi
done

if (($# == 0)); then
    bash scripts/check.sh
fi
if ((${#library_tests[@]})); then
    cargo test --locked --all-features "${library_tests[@]}"
    cargo test --locked --no-default-features "${library_tests[@]}"
fi
if ((${#editor_tests[@]})); then
    cargo test --locked -p "$editor" --all-features "${editor_tests[@]}"
fi
if ((${#showcase_tests[@]})); then
    cargo test --locked -p "$showcase" --all-features "${showcase_tests[@]}"
fi

git diff --check HEAD
