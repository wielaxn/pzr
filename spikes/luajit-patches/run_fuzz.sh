#!/usr/bin/env bash
# Step 6.1a fuzz campaign: tests/fuzz_tables.lua.in under the sanitizer build, several workers at low priority.
# Usage: spikes/luajit-patches/run_fuzz.sh <variant> <workers> <total-seconds> <run-name> [slice-seconds]
#   variant = a sanitizer build (all-asan); workers = parallel processes (leave cores for other agents);
#   each worker runs slices of <slice-seconds> (default 60) until the time is up, cycling through the modes
#   JIT on / every loop compiled at once / JIT off (hot twice as often: it reaches the most compiler paths),
#   and a new seed per slice (seed = run number * 1,000,000 + worker * 10,000 + slice).
#   Every fourth slice runs with the collector always running (FUZZ_GC=stress).
# Results: .local/spikes/luajit-patches/fuzz/<run-name>/ : summary.txt (one line per slice), fail-* (cases the fuzzer
#   judged wrong), crash-* (a slice that died: exit status, last case, sanitizer report), stderr.<worker> (UBSan sites).
set -uo pipefail
variant=$1; workers=$2; total=$3; run=$4; slice=${5:-60}
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../.." && pwd)
out="$root/.local/spikes/luajit-patches"; dir="$out/fuzz/$run"
mkdir -p "$dir"
. "$here/san_env.sh" "$dir"
bin="$out/target-$variant/x86_64-unknown-linux-gnu/release/ljp"
test="$here/tests/fuzz_tables.lua.in"
runnum=$(printf '%s' "$run" | cksum | cut -d' ' -f1); runnum=$((runnum % 900 + 1))
end=$(( $(date +%s) + total ))
modes=("" "--hotloop 1" "" "--jit off" "--hotloop 1")
worker() {
  local w=$1 s=0
  while [ "$(date +%s)" -lt "$end" ]; do
    s=$((s + 1))
    local seed=$((runnum * 1000000 + w * 10000 + s))
    local m=${modes[$(((s + w) % ${#modes[@]}))]}
    local left=$((end - $(date +%s))); [ "$left" -gt "$slice" ] && left=$slice; [ "$left" -lt 5 ] && break
    local o="$dir/slice-$w-$s.out" e="$dir/slice-$w-$s.err"
    local gc=normal; [ $((s % 4)) -eq 0 ] && gc=stress
    FUZZ_GC=$gc FUZZ_OUT="$dir" FUZZ_SEED=$seed FUZZ_SECONDS=$left nice -n 19 "$bin" eval "$test" $m > "$o" 2> "$e"
    local rc=$?
    local sum; sum=$(grep -a '^FUZZ-SUMMARY' "$o" | head -1)
    echo "worker=$w slice=$s mode='${m:-on}' gc=$gc rc=$rc ${sum:-NO-SUMMARY}" >> "$dir/summary.txt"
    if [ $rc -ne 0 ] || [ -z "$sum" ] || grep -aq 'ERROR: AddressSanitizer\|LuaJIT ASSERT' "$e"; then
      { echo "mode='${m:-on}' seed=$seed rc=$rc"; echo "last case: $(grep -a '^CASE' "$o" | tail -1)"; grep -av 'runtime error\|^0x\|^ *\^\|note: pointer\|memory cannot' "$e" | head -60; } > "$dir/crash-$w-$s.txt"
    fi
    grep -a 'runtime error' "$e" >> "$dir/stderr.$w"
    rm -f "$o" "$e"
  done
}
for w in $(seq 1 "$workers"); do worker "$w" & done
wait
echo "fuzz run $run done: $(wc -l < "$dir/summary.txt") slices, $(ls "$dir"/crash-* 2>/dev/null | wc -l) crashes, $(ls "$dir"/fail-* 2>/dev/null | grep -vc ubdiff) failed cases ($(ls "$dir"/fail-ubdiff-* 2>/dev/null | wc -l) programs with undefined behaviour differ)"
