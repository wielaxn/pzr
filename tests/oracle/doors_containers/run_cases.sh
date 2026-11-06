#!/bin/zsh
# usage: run_cases.sh RUNNAME [port]   runs tests/sim/cases/doors_containers/all.jsonl on the stock server (guard, one slot, silent, fast stop)
cd "$(dirname "$0")/../../.."
id=$1; port=${2:-27856}
mkdir -p .local/scratch
timeout 2400 python3 tools/oracle/resource_guard.py run --role doors -- python3 tools/oracle/sim.py --cases tests/sim/cases/doors_containers/all.jsonl --id $id --bot --fast-stop --port $port --timeout 900 > .local/scratch/$id.out 2>&1
tail -4 .local/scratch/$id.out
