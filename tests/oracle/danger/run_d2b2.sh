#!/bin/zsh
# DANGER-PROBE-2 reach of a standing zombie again, the move at attack start + 58 (the first run moved it at + 32, before the collision, and every cell read 0 wounds: void)
cd "$(dirname "$0")/../../.."
python3 tests/oracle/danger/danger_run.py d2b_reach 'Pz.d2b = { n = 40, cells = { "reach_0.9", "reach_1.0", "reach_1.05", "reach_1.1", "swing_none" } }' --main d2b_blocks.lua --seconds 3000 | cut -c1-260
