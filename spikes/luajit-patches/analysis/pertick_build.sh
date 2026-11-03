#!/usr/bin/env bash
# Builds the step 2.7 per-tick benchmark (spikes/lua-load, copied unchanged to .local/ljp-pertick so that spike's
# directory is not touched) against the patched LuaJIT tree made by `build.sh all all`. Variants E and F of
# analysis/pertick_compare.py use the result.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd); root=$(cd "$here/../.." && pwd)
copy="$root/.local/ljp-pertick"; tree="$root/.local/spikes/luajit-patches/luajit-src-all"
[ -d "$tree" ] || { echo "run spikes/luajit-patches/build.sh all all first"; exit 1; }
rm -rf "$copy"; mkdir -p "$copy"
cp -r "$root/spikes/lua-load/"{Cargo.toml,Cargo.lock,src,analysis} "$copy/"
cd "$copy"
LUA_VARIANT=ljp_all CARGO_TARGET_DIR="$copy/target-E" nice -n 19 cargo build --release -j 2 --features luajit \
  --config "patch.crates-io.luajit-src.path=\"$tree\""
