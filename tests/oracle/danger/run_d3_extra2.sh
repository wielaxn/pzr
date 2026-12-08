#!/bin/zsh
# DANGER-PROBE-3 timelines again, with the parts set so that overall health starts near 12 (overall health = 100 minus the sum over the parts of share x loss; the shares add to about 505)
cd "$(dirname "$0")/../../.."
run() { python3 tests/oracle/danger/danger_run.py "$1" "Pz.d3 = { tag = \"$1\", $2 }" --main d3_runs.lua --seconds ${3:-420} | cut -c1-260; }
for r in a b c; do
  run d3_bleed2_$r "mode = 'bleed', hp = 84" 300
  run d3_bite2_$r "mode = 'bite', hp = 82.5" 300
done
