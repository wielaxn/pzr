#!/bin/zsh
# usage: run.sh PROBE.lua RUNNAME [port]   runs a crafting probe or case file behind the oracle guard and prints its labelled lines
cd "$(dirname "$0")/../../.."
f=$1; id=$2; port=${3:-27741}
case $f in
  *.jsonl) src=(--cases $f);;
  *) src=(--script $f);;
esac
timeout 1500 python3 tools/oracle/resource_guard.py run --role craft -- python3 tools/oracle/sim.py $src --id $id --bot --fast-stop --port $port --timeout 600 > .local/scratch/$id.out 2>&1
tail -3 .local/scratch/$id.out
