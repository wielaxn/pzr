#!/usr/bin/env bash
# Runs the movement cases of spec/sim/movement-combat.md on the stock server, one server at a time (golden: .local/golden/sim/move_*).
# usage: tests/oracle/sim/run_move.sh [port] [file ...]
set -u
cd "$(dirname "$0")/../../.."
PORT=${1:-27640}; shift
FILES=${*:-"endurance load sprint shoes bags torso legs pain adrenaline combined"}
for f in $FILES; do
  timeout 280 python3 tools/oracle/sim.py --bot --port "$PORT" --timeout 240 --cases "tests/sim/cases/move/$f.jsonl" --id "move_$f" 2>&1 | grep -E "run |FAIL"
done
