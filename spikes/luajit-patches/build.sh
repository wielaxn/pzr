#!/usr/bin/env bash
# Builds the spike against a copy of the pinned LuaJIT source with a patch series applied.
# Usage (from anywhere): spikes/luajit-patches/build.sh <variant> [patch ...]
#   <patch> is a file name under patches/ or "all" for every NNNN-*.patch in order.
#   The pinned source is the `luajit-src` crate that mlua's vendored build uses (version in PINNED below). It is
#   copied from the cargo registry (fetched with `cargo fetch` if missing) to
#   .local/spikes/luajit-patches/luajit-src-<variant>, the patches are applied with `patch -p1`, and the spike is
#   built with `[patch.crates-io] luajit-src` pointing at the copy (passed with --config, so no Cargo.toml edit).
#   The binary lands in .local/spikes/luajit-patches/target-<variant>/release/ljp.
#   Builds run at low priority with two jobs (another agent benchmarks on this machine).
#   LJP_SANITIZE=1: sanitizer build for step 6.1a (see docs/plans/spikes/luajit-patches.md, "Hardening"): the VM is
#   compiled with AddressSanitizer + UBSan, the system allocator (LUAJIT_USE_SYSMALLOC, so every GC object is a
#   separate heap block that the sanitizer tracks; mlua already passes its own allocator, which also ends in the
#   system malloc), the VM's internal assertions and API checks (LUA_USE_ASSERT, LUA_USE_APICHECK), -O1 and frame
#   pointers. The flags go through TARGET_CFLAGS, which only the target objects use (buildvm and minilua stay plain).
#   The Rust binary is linked with the sanitizer runtimes. Use a variant name that says so, e.g. `all-asan`.
#   LJP_COVERAGE=1: gcov build instead (variant name e.g. `all-cov`), see run_cov.sh.
set -euo pipefail
PINNED=210.7.4+c6ffc14          # luajit-src crate version = LuaJIT 2.1 rolling, git c6ffc14 (relver 1788856981)
variant=$1; shift
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
out="$root/.local/spikes/luajit-patches"
work="$out/luajit-src-$variant"
src=$(ls -d "$HOME"/.cargo/registry/src/*/luajit-src-$PINNED 2>/dev/null | head -1 || true)
if [ -z "$src" ]; then (cd "$here" && cargo fetch -q); src=$(ls -d "$HOME"/.cargo/registry/src/*/luajit-src-$PINNED | head -1); fi
patches=()
for p in "$@"; do
  if [ "$p" = all ]; then for f in "$here"/patches/[0-9][0-9][0-9][0-9]-*.patch; do patches+=("$(basename "$f")"); done
  else patches+=("$p"); fi
done
mkdir -p "$out"; rm -rf "$work"; cp -r "$src" "$work"; chmod -R u+w "$work"
for p in "${patches[@]}"; do echo "apply $p"; (cd "$work" && patch -p1 -s --no-backup-if-mismatch < "$here/patches/$p"); done
printf '%s\n' "${patches[@]}" > "$work/APPLIED_PATCHES"
cd "$here"
if [ "${LJP_SANITIZE:-0}" = 1 ]; then
  san="-fsanitize=address,undefined -fno-omit-frame-pointer"
  export TARGET_CFLAGS="$san -g -O1 -DLUAJIT_USE_SYSMALLOC -DLUA_USE_ASSERT -DLUA_USE_APICHECK"
  export TARGET_LDFLAGS="$san"   # the luajit command-line tool the Makefile also links
  export RUSTFLAGS="${RUSTFLAGS:-} -C linker=$here/san-linker.sh"
fi
tflag=(); rel=release
# With --target the sanitizer link flags apply to the binary only, not to the build scripts.
if [ "${LJP_SANITIZE:-0}" = 1 ]; then tflag=(--target x86_64-unknown-linux-gnu); rel=x86_64-unknown-linux-gnu/release; fi
if [ "${LJP_COVERAGE:-0}" = 1 ]; then
  # gcov build (not sanitized): which lines of the VM a test run reaches. The .gcda files land next to the objects.
  export TARGET_CFLAGS="--coverage -O1 -g -fno-omit-frame-pointer -DLUAJIT_USE_SYSMALLOC -DLUA_USE_ASSERT -DLUA_USE_APICHECK"
  export TARGET_LDFLAGS="--coverage"
  export RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=--coverage"
fi
CARGO_TARGET_DIR="$out/target-$variant" nice -n 19 \
  cargo build --release -j 2 "${tflag[@]}" --config "patch.crates-io.luajit-src.path=\"$work\""
echo "built $out/target-$variant/$rel/ljp"
