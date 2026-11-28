#!/usr/bin/env bash
# Build the Printable Threads SolidCraft plugin: a WebAssembly component, its generated
# plugin.json, and installable zips in solidcraft/dist/: printable-threads-<v>.zip with the
# docked panel (SolidCraft 0.50+) and printable-threads-<v>-solidcraft-0.47.zip without it.
#
# Needs: rustup target add wasm32-unknown-unknown; cargo install wasm-tools.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
pkg="$here/package/printable-threads"
dist="$here/dist"

cd "$here/plugin"
cargo test --quiet
cargo build --release --target wasm32-unknown-unknown --lib
wasm-tools component new target/wasm32-unknown-unknown/release/printable_threads.wasm \
  -o "$pkg/printable-threads.wasm"
cargo run --quiet --bin pt-dev -- manifest > "$pkg/plugin.json"

if command -v solidcraft-cli >/dev/null; then
  solidcraft-cli plugin check "$pkg"
  # The host's own tests: tests/*.json run through plugin.run with the app's limits.
  if [ "${SKIP_HOST_TESTS:-}" != 1 ]; then solidcraft-cli plugin test "$pkg" --require-cases; fi
else
  echo "solidcraft-cli not found: skipping plugin check and host tests" >&2
fi
version="$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))["version"])' "$pkg/plugin.json")"
mkdir -p "$dist"
rm -f "$dist/printable-threads-$version.zip" "$dist/printable-threads-$version-solidcraft-0.47.zip"
# The zip holds one folder named after the plugin id, as Install expects.
(cd "$here/package" && zip -qrX "$dist/printable-threads-$version.zip" printable-threads -x '*/.DS_Store')
echo "$dist/printable-threads-$version.zip"

# The same plugin without the panel, for SolidCraft 0.47 (no ui@0.1).
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
cp -R "$pkg" "$stage/printable-threads"
cargo build --release --target wasm32-unknown-unknown --lib --no-default-features --target-dir target/nopanel
wasm-tools component new target/nopanel/wasm32-unknown-unknown/release/printable_threads.wasm \
  -o "$stage/printable-threads/printable-threads.wasm"
cargo run --quiet --bin pt-dev -- manifest --no-panel > "$stage/printable-threads/plugin.json"
if command -v solidcraft-cli >/dev/null; then solidcraft-cli plugin check "$stage/printable-threads"; fi
(cd "$stage" && zip -qrX "$dist/printable-threads-$version-solidcraft-0.47.zip" printable-threads -x '*/.DS_Store')
echo "$dist/printable-threads-$version-solidcraft-0.47.zip"
