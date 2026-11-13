#!/bin/zsh
# usage: run.sh RUNNAME PORT PROBE.lua [PROBE2.lua ...] [-- EXTRA sim.py ARGS]
# Runs probes (joined after tests/oracle/items_wave/probes/lib.lua) in one stock dedicated-server session behind the resource guard
# (one server slot, silent, scratch cache, one bot). Output: .local/golden/sim/RUNNAME/<run>/out.jsonl, console .local/scratch/RUNNAME.out
cd "$(dirname "$0")/../../.."
id=$1; port=$2; shift 2
src=(--script tests/oracle/items_wave/probes/lib.lua)
extra=()
while (( $# )); do
  if [[ $1 == -- ]]; then shift; extra=("$@"); break; fi
  src+=(--script "$1"); shift
done
mkdir -p .local/scratch
timeout 3000 python3 tests/oracle/items_wave/fastguard.py run --role loot -- python3 tools/oracle/sim.py "${src[@]}" --id $id --bot --fast-stop --port $port --data vlib.lua=tests/oracle/vehicles/probes/vlib.lua --timeout 1500 --timeout-ticks 40000 "${extra[@]}" > .local/scratch/$id.out 2>&1
tail -6 .local/scratch/$id.out
