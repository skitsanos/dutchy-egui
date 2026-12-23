#!/usr/bin/env bash
# Usage: install-tool.sh URL SHA256 BINARY
# Download a release archive, verify its pinned digest and put BINARY on PATH.
set -euo pipefail

url=$1 sha256=$2 binary=$3
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
bin="$RUNNER_TEMP/tools"
mkdir -p "$bin" "$work/files"

curl --fail --silent --show-error --location --retry 3 --max-time 120 --output "$work/archive" "$url"
echo "$sha256  $work/archive" | sha256sum --check --quiet
tar -xzf "$work/archive" -C "$work/files"
install -m 755 "$(find "$work/files" -type f -name "$binary" -print -quit)" "$bin/$binary"
echo "$bin" >> "$GITHUB_PATH"
"$bin/$binary" --version
