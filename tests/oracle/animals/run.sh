#!/bin/zsh
# usage: run.sh PROBE.lua RUNNAME [port] [extra sim.py args]   runs an animals/farming probe behind the oracle guard (one server slot), prints the tail
cd "$(dirname "$0")/../../.."
f=$1; id=$2; port=${3:-27830}; extra=(${@:4})
mkdir -p .local/scratch
timeout 2400 python3 tools/oracle/resource_guard.py run --role animals -- python3 tools/oracle/sim.py --script $f --id $id --bot --fast-stop $extra --port $port --timeout 900 --timeout-ticks 60000 > .local/scratch/$id.out 2>&1
tail -3 .local/scratch/$id.out
