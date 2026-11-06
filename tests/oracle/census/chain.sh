#!/usr/bin/env bash
# Census, then the sweep with every census table doubled, inside ONE server slot (run as: resource_guard.py run -- bash chain.sh).
set -u
cd "$(dirname "$0")/../../.."
S=${PZR_CENSUS_TMP:-.local/scratch/census_tmp}
mkdir -p "$S"
python3 tests/oracle/census/run_census.py --name census_a --timeout 240 || exit 1
CENSUS=$(ls -t .local/golden/census/census_a/*.census.jsonl | head -1)
python3 tests/oracle/census/names_for_scaling.py "$CENSUS" > $S/names_all.txt
wc -l $S/names_all.txt
python3 tests/oracle/census/gen_scale_mod.py $S/names_all.txt > $S/PzrScale_all.lua
python3 tests/oracle/census/sweep.py all $S/PzrScale_all.lua
