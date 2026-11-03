#!/usr/bin/env bash
# Builds the spike against a patched copy of the `lua-src` crate's Lua 5.1.5 sources.
# Usage: patches/build-variant.sh <variant-name> [patch-file ...]     (run from spikes/lua-load)
#   The patches are applied in the order given to a fresh copy of the crate from the cargo registry
#   (the copy lives in .local/spikes/lua-load/lua-src-<variant>, outside the repository), and the spike is
#   built with `[patch.crates-io] lua-src` pointing at it, passed on the command line so no Cargo.toml changes.
#   The binary lands in .local/spikes/lua-load/target-<variant>/release/lua-load-spike.
set -euo pipefail
variant=$1; shift
here=$(cd "$(dirname "$0")/.." && pwd)
root=$(cd "$here/../.." && pwd)
work="$root/.local/spikes/lua-load/lua-src-$variant"
src=$(ls -d "$HOME"/.cargo/registry/src/*/lua-src-551.0.2 | head -1)
rm -rf "$work"; cp -r "$src" "$work"
for p in "$@"; do (cd "$work" && patch -p1 -s < "$here/patches/$p"); done
cd "$here"
LUA_VARIANT=$variant CARGO_TARGET_DIR="$root/.local/spikes/lua-load/target-$variant" \
  cargo build --release -j 4 --features lua51 \
  --config "patch.crates-io.lua-src.path=\"$work\""
