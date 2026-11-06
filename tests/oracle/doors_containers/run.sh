#!/bin/zsh
# usage: run.sh RUNNAME PORT PROBE.lua [PROBE2.lua ...]   runs probes (joined in order, one server session) behind the oracle guard (one server slot, silent, fast stop)
cd "$(dirname "$0")/../../.."
id=$1; port=$2; shift 2
src=()
extra=(${=DC_EXTRA})   # e.g. DC_EXTRA="--data doorsprites.txt=.local/scratch/dc/doorsprites.txt"
for f in "$@"; do src+=(--script "$f"); done
mkdir -p .local/scratch
timeout 2400 python3 tools/oracle/resource_guard.py run --role doors -- python3 tools/oracle/sim.py "${src[@]}" "${extra[@]}" --id $id --bot --fast-stop --port $port --timeout 1200 --timeout-ticks 30000 > .local/scratch/$id.out 2>&1
tail -4 .local/scratch/$id.out
