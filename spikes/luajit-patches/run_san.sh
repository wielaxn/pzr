#!/usr/bin/env bash
# Step 6.1a: the correctness suite (run_tests.sh) under the sanitizer build, and the UBSan reports reduced to unique sites.
# Usage: spikes/luajit-patches/run_san.sh <variant> [rounds]    variant = a build.sh variant built with LJP_SANITIZE=1
#   (e.g. all-asan, stock-asan). Reports land in .local/spikes/luajit-patches/san/<variant>/ (stderr.<pid>, sites.txt).
#   AddressSanitizer stops the process at the first error (report in stderr.<pid>). UBSan reports and goes on, because the
#   stock VM has undefined-behaviour sites of its own (see the doc); `ubsan_sites.sh` diffs the sites. Stack traces are off: the
#   sanitizer unwinder crashes walking through the assembly frames of a trace exit.
set -uo pipefail
variant=$1; rounds=${2:-20000}
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../.." && pwd)
out="$root/.local/spikes/luajit-patches"; rep="$out/san/$variant"
mkdir -p "$rep"; rm -f "$rep"/stderr.* "$rep"/sites.txt
. "$here/san_env.sh" "$rep"
export LJP_REAL="$out/target-$variant/x86_64-unknown-linux-gnu/release/ljp" LJP_SAN_REPORTS="$rep" LJP_BIN="$here/san_wrap.sh"
nice -n 19 "$here/run_tests.sh" "$variant" "$rounds"
echo "asan errors: $(cat "$rep"/stderr.* 2>/dev/null | grep -ac 'ERROR: AddressSanitizer')  assertion failures: $(cat "$rep"/stderr.* 2>/dev/null | grep -ac 'LuaJIT ASSERT')"
"$here/ubsan_sites.sh" "$variant"
