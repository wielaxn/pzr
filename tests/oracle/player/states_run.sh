#!/bin/zsh
# usage: run.sh RUNNAME PORT PROBE.lua [PROBE2.lua ...]   joins tests/oracle/injury/probes/lib.lua first, then the probes, in one stock-server session
# (behind the oracle guard and the player-oracle lock; one slot, silent, fast stop). Results: .local/golden/sim/<RUNNAME>/<run-id>/out.jsonl
cd "$(dirname "$0")/../../.."
id=$1; port=$2; shift 2
src=(--script tests/oracle/injury/probes/lib.lua)
for f in "$@"; do src+=(--script "$f"); done
mkdir -p .local/scratch
flock .local/player-oracle.lock timeout 3000 python3 tools/oracle/resource_guard.py run --role player -- python3 tools/oracle/sim.py "${src[@]}" --id $id --bot --fast-stop --port $port --timeout 1500 --timeout-ticks 60000 > .local/scratch/$id.out 2>&1
tail -4 .local/scratch/$id.out
