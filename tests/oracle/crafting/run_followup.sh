#!/bin/zsh
# usage: run_followup.sh RUNNAME  runs followup_skills.lua and followup_evolved.lua in one server session over the sample lists
cd "$(dirname "$0")/../../.."
id=$1; port=${2:-27743}
S=(--script tests/oracle/crafting/probes/followup_skills.lua --data pzr_craft_list.txt=tests/sim/cases/crafting/sample_recipes.tsv --script tests/oracle/crafting/probes/followup_evolved.lua --data pzr_evolved_list.txt=tests/sim/cases/crafting/sample_evolved.tsv)
timeout 3000 python3 tools/oracle/resource_guard.py run --role craft -- python3 tools/oracle/sim.py "${S[@]}" --id $id --bot --fast-stop --port $port --timeout 2000 > .local/scratch/$id.out 2>&1
tail -3 .local/scratch/$id.out
