#!/bin/zsh
# usage: run_server.sh RUNNAME PORT PROBE.lua [PROBE2.lua ...]   server-side danger probes (joined in order after tests/oracle/injury/probes/lib.lua) behind the oracle guard
# (one server slot, silent, fast stop); the golden lands in .local/golden/sim/RUNNAME/<run-id>/out.jsonl and is copied to .local/golden/danger_probes/RUNNAME/ by the caller.
cd "$(dirname "$0")/../../.."
id=$1; port=$2; shift 2
src=(--script tests/oracle/injury/probes/lib.lua)
for f in "$@"; do src+=(--script "$f"); done
mkdir -p .local/scratch
timeout 5400 python3 tools/oracle/resource_guard.py run --role injury -- python3 tools/oracle/sim.py "${src[@]}" --id $id --bot --fast-stop --port $port --timeout 3000 --timeout-ticks 120000 > .local/scratch/$id.out 2>&1
tail -4 .local/scratch/$id.out
