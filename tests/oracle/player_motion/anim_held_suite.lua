-- One client session for the ANIM-HELD measurements (queue ANIM-HELD, specs spec/sim/action-animations.md, spec/sim/held-items.md): the movement during timed
-- actions, then the held and attached items. A start of the stock client costs minutes and 4 GB, so both scripts run in one session. Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label anim_held --script tests/oracle/player_motion/anim_held_suite.lua
Pz.suite = true
Pz.dofile("action_move.lua")
Pz.log({ ev = "section_done", file = "action_move.lua" })
Pz.dofile("held_items.lua")
Pz.log({ ev = "section_done", file = "held_items.lua" })
Pz.done()
