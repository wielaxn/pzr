#!/usr/bin/env bash
# Step 6.1a: which of the lines the patch series adds do the existing tests and the fuzzer reach?
# Usage: spikes/luajit-patches/run_cov.sh <variant> <fuzz-seconds-per-mode>   (variant built with LJP_COVERAGE=1)
# Prints the report after run_tests.sh alone, then after the fuzzer (JIT on, hot, off; one more run with the collector
# always running). Needs the work tree of the series (analysis/patch_coverage.py).
set -uo pipefail
variant=$1; secs=${2:-120}
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../.." && pwd)
out="$root/.local/spikes/luajit-patches"; bin="$out/target-$variant/release/ljp"
obj=$(ls -d "$out"/target-$variant/release/build/mlua-sys/*/out/luajit-build/src | head -1)
find "$obj" -name '*.gcda' -delete
nice -n 19 "$here/run_tests.sh" "$variant" 20000 > "$out/cov_$variant.tests.log" 2>&1
echo "== after the existing tests =="
python3 "$here/analysis/patch_coverage.py" "$obj" "$out/work"
mkdir -p "$out/cov_fuzz_$variant"
for m in "" "--hotloop 1" "--jit off"; do
  FUZZ_OUT="$out/cov_fuzz_$variant" FUZZ_SEED=4242 FUZZ_SECONDS=$secs nice -n 19 "$bin" eval "$here/tests/fuzz_tables.lua.in" $m > /dev/null 2>&1
done
FUZZ_GC=stress FUZZ_OUT="$out/cov_fuzz_$variant" FUZZ_SEED=4243 FUZZ_SECONDS=$secs nice -n 19 "$bin" eval "$here/tests/fuzz_tables.lua.in" --hotloop 1 > /dev/null 2>&1
echo "== after the existing tests and the fuzzer =="
python3 "$here/analysis/patch_coverage.py" "$obj" "$out/work"
