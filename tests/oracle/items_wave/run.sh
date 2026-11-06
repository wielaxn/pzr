#!/bin/zsh
# usage: run.sh RUNNAME PORT PROBE.lua [PROBE2.lua ...] [-- EXTRA sim.py ARGS]   runs probes (joined in order after probes/lib.lua, one server session) behind the oracle guard
# (one server slot, silent, fast stop). Output: .local/golden/sim/RUNNAME/<run>/out.jsonl
cd "$(dirname "$0")/../../.."
id=$1; port=$2; shift 2
src=(--script tests/oracle/items_wave/probes/lib.lua)
extra=()
while (( $# )); do
  if [[ $1 == -- ]]; then shift; extra=("$@"); break; fi
  src+=(--script "$1"); shift
done
mkdir -p .local/scratch
timeout 3000 python3 tests/oracle/items_wave/fastguard.py run --role items_wave -- python3 tools/oracle/sim.py "${src[@]}" --id $id --bot --fast-stop --port $port --data vlib.lua=tests/oracle/vehicles/probes/vlib.lua --timeout 1500 --timeout-ticks 40000 "${extra[@]}" > .local/scratch/$id.out 2>&1
tail -6 .local/scratch/$id.out
