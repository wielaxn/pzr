#!/usr/bin/env bash
# Micro benchmark comparison (step 2.8). Interleaved rounds; each round runs every variant once, in its own
# process, pinned to one core, each case repeated --repeat times (median taken in-process). Raw lines go to
# .local/spikes/luajit-patches/bench_raw.tsv; analysis/bench_summary.py prints medians over the rounds.
# Usage: spikes/luajit-patches/bench.sh [rounds] [repeat] [core]
# Do not run while another benchmark runs on this machine (check `pgrep -af lua-load-spike`).
set -euo pipefail
rounds=${1:-3}; repeat=${2:-9}; core=${3:-25}
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../.." && pwd); out="$root/.local/spikes/luajit-patches"
raw="$out/bench_raw.tsv"; : > "$raw"
variants=("stock:--jit on" "stock:--jit off" "all:--jit on" "all:--jit off" "p1:--jit on" "puc:")
for r in $(seq "$rounds"); do
  echo "round $r, load: $(cut -d' ' -f1-3 /proc/loadavg)" | tee -a "$out/bench_load.txt"
  for v in "${variants[@]}"; do
    name=${v%%:*}; flags=(${v#*:})
    taskset -c "$core" "$out/target-$name/release/ljp" bench "$name" "${flags[@]}" --repeat "$repeat" | sed "s/^/$r\t/" >> "$raw"
  done
done
python3 -I "$here/analysis/bench_summary.py" "$raw"
