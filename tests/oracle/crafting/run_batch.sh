#!/bin/zsh
# usage: run_batch.sh RUNNAME CRAFT_LIST.tsv [EVOLVED_LIST.tsv] [port]  runs craft_batch.lua (and evolved_batch.lua) in one server session
cd "$(dirname "$0")/../../.."
id=$1; list=$2; evo=${3:-}; port=${4:-27741}
S=(--script tests/oracle/crafting/probes/craft_batch.lua --data pzr_craft_list.txt=$list)
if [[ -n $evo ]]; then S+=(--script tests/oracle/crafting/probes/evolved_batch.lua --data pzr_evolved_list.txt=$evo); fi
timeout 2400 python3 tools/oracle/resource_guard.py run --role craft -- python3 tools/oracle/sim.py "${S[@]}" --id $id --bot --fast-stop --port $port --timeout 1500 > .local/scratch/$id.out 2>&1
tail -3 .local/scratch/$id.out
