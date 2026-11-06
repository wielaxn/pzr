#!/usr/bin/env bash
# Runs the combat cases of spec/sim/movement-combat.md on the stock server, one server at a time (golden: .local/golden/sim/combat_*).
# usage: tests/oracle/sim/run_combat.sh [port]
set -u
cd "$(dirname "$0")/../../.."
PORT=${1:-27640}
for f in config crit jam; do
  timeout 290 python3 tools/oracle/sim.py --bot --port "$PORT" --timeout 270 --cases "tests/sim/cases/combat/$f.jsonl" --id "combat_$f" 2>&1 | grep -E "run |FAIL"
done
