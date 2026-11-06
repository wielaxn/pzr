#!/bin/zsh
# usage: run.sh RUNNAME PORT LIB.lua PROBE.lua [PROBE2.lua ...] -- [sim.py options]
# Joins the library (raw) and the probes (each in a do-block) into .local/scratch/RUNNAME.lua and runs it in one stock server session behind the guard
# (role worldwave, one slot, bot, silent, fast stop). Output .local/golden/sim/RUNNAME/<stamp>/out.jsonl, console .local/scratch/RUNNAME.out.
cd "$(dirname "$0")/../../.."
id=$1; port=$2; shift 2
files=(); extra=()
while (( $# )); do
  if [[ $1 == -- ]]; then shift; extra=("$@"); break; fi
  files+=("$1"); shift
done
mkdir -p .local/scratch
python3 tests/oracle/world_wave/join.py .local/scratch/$id.lua "${files[@]}"
timeout 5400 python3 tools/oracle/resource_guard.py run --role worldwave -- python3 tools/oracle/sim.py --script .local/scratch/$id.lua --id $id --bot --fast-stop --port $port --timeout 3000 --timeout-ticks 80000 "${extra[@]}" > .local/scratch/$id.out 2>&1
tail -4 .local/scratch/$id.out
