#!/bin/zsh
# usage: run_cases.sh RUNNAME PORT CASES.jsonl [CASES2.jsonl ...]   joins the case files into one scratch file and runs them in one stock server session
# behind the oracle guard (golden: .local/golden/sim/RUNNAME). Used for the eating cases (many hundreds of cases, one server start).
cd "$(dirname "$0")/../../.."
id=$1; port=$2; shift 2
mkdir -p .local/scratch
cat "$@" > .local/scratch/$id.cases.jsonl
timeout 3000 python3 tests/oracle/items_wave/fastguard.py run --role items_wave -- python3 tools/oracle/sim.py --cases .local/scratch/$id.cases.jsonl --id $id --bot --fast-stop --port $port --timeout 1500 --timeout-ticks 40000 > .local/scratch/$id.out 2>&1
tail -6 .local/scratch/$id.out
