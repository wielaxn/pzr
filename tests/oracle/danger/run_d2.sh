#!/bin/zsh
# DANGER-PROBE-2: the defence cells, 100 trials each (one session, about 75 minutes)
cd "$(dirname "$0")/../../.."
python3 tests/oracle/danger/danger_run.py d2_full 'Pz.d2 = { n = 100, cells = { "hands", "hands_f0s0", "hands_f10s10", "hammer_l0", "hammer_l5", "axe2h_l0", "axe2h_l5", "pistol", "rifle", "spear", "sledge", "hands_endu2", "hands_tired2" } }' --main d2_defend.lua --seconds 9000 | cut -c1-260
