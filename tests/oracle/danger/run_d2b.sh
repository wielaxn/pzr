#!/bin/zsh
# DANGER-PROBE-2 part II: the reach at the collision moment and the swing block, 40 trials per cell (about 25 minutes)
cd "$(dirname "$0")/../../.."
python3 tests/oracle/danger/danger_run.py d2b_full 'Pz.d2b = { n = 40, cells = { "reach_0.9", "reach_1.0", "reach_1.05", "reach_1.1", "crawler_reach_1.0", "crawler_reach_1.2", "crawler_reach_1.3", "crawler_reach_1.4", "swing_none", "swing_10", "swing_20" } }' --main d2b_blocks.lua --seconds 5400 | cut -c1-260
