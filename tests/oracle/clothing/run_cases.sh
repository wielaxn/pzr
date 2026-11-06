#!/bin/zsh
# usage: run_cases.sh RUNNAME [port]   runs the clothing case families (python3 tests/sim/gen_clothing.py writes them and the joined file
# .local/scratch/clothing_all.jsonl) on the stock server: guard, one slot, silent, fast stop
cd "$(dirname "$0")/../../.."
id=$1; port=${2:-28441}
(cd tests/sim && python3 gen_clothing.py > /dev/null)
mkdir -p .local/scratch
timeout 2400 python3 tools/oracle/resource_guard.py run --role clothing -- python3 tools/oracle/sim.py --cases .local/scratch/clothing_all.jsonl --id $id --bot --fast-stop --port $port --timeout 900 > .local/scratch/$id.out 2>&1
tail -4 .local/scratch/$id.out
