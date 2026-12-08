#!/bin/zsh
# DANGER-PROBE-6 again with the player NOT in god mode (the first sessions read every moodle 0 because a god-mode body is not updated)
cd "$(dirname "$0")/../../.."
run() { python3 tests/oracle/danger/danger_run.py "$1" "Pz.d6 = { $2 }" --main d6_ui.lua --seconds ${3:-420} | cut -c1-260; }
for s in 1 2 3; do run d6b_moodles_$s "mode = 'moodles', session = $s" 300; done
run d6b_levels "mode = 'levels'" 400
run d6b_dead "mode = 'dead'" 300
