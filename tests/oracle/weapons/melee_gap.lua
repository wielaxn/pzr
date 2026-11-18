-- WPN-PROBE-MELEE-3, the melee delay part only (a short run): is a press during the melee delay refused, queued or taken. See melee_timing.lua. Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label melee_gap --script tests/oracle/weapons/melee_gap.lua --seconds 600
Pz.m3GapOnly = true
Pz.suite = true
Pz.dofile("melee_timing.lua")
Pz.done()
