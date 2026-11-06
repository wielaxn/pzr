#!/bin/zsh
# usage: run.sh PROBE.lua|CASES.jsonl RUNNAME [port]   runs a vehicle probe behind the oracle guard (one server slot) and prints the tail
cd "$(dirname "$0")/../../.."
f=$1; id=$2; port=${3:-27761}; extra=(${@:4})
case $f in
  *.jsonl) src=(--cases $f);;
  *) src=(--script $f);;
esac
mkdir -p .local/scratch
timeout 1500 python3 tools/oracle/resource_guard.py run --role vehicles -- python3 tools/oracle/sim.py $src --id $id --bot --fast-stop --data vlib.lua=tests/oracle/vehicles/probes/vlib.lua $extra --port $port --timeout 600 > .local/scratch/$id.out 2>&1
tail -3 .local/scratch/$id.out
