#!/bin/zsh
# usage: run_replace.sh [port]   the two runs behind spec/sim/crafting.md R13: the focused cases and the 39 recipes whose output names an input's item type
# (both behind the oracle guard, one slot each, silent). Check: python3 tests/oracle/sim/check_crafting.py
cd "$(dirname "$0")/../../.."
port=${1:-27871}
mkdir -p .local/scratch
timeout 900 python3 tools/oracle/resource_guard.py run --role craft -- python3 tools/oracle/sim.py --script tests/oracle/crafting/probes/replace_outputs.lua --id craft_replace2 --bot --fast-stop --port $port --timeout 300 > .local/scratch/craft_replace2.out 2>&1
tail -2 .local/scratch/craft_replace2.out
timeout 900 python3 tools/oracle/resource_guard.py run --role craft -- python3 tools/oracle/sim.py --script tests/oracle/crafting/probes/replace_batch.lua --data pzr_craft_list.txt=tests/oracle/crafting/replace_shapes.tsv --id craft_replace3 --bot --fast-stop --port $port --timeout 600 > .local/scratch/craft_replace3.out 2>&1
tail -2 .local/scratch/craft_replace3.out
