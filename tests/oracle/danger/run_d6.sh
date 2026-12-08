#!/bin/zsh
# DANGER-PROBE-6 sessions (UI pictures with shots): the object's methods, four moodles (three sessions), levels, dead moodles
cd "$(dirname "$0")/../../.."
run() { python3 tests/oracle/danger/danger_run.py "$1" "Pz.d6 = { $2 }" --main d6_ui.lua --seconds ${3:-420} | cut -c1-260; }
run d6_api "mode = 'api'" 240
for s in 1 2 3; do run d6_moodles_$s "mode = 'moodles', session = $s" 300; done
run d6_levels "mode = 'levels'" 400
run d6_dead "mode = 'dead'" 300
