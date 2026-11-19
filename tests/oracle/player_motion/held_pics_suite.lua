-- One client session for the held-item pictures at zoom 0.5 (queue WPN-6 B5, harness tools/parity/held_stockpic): every state of the held-items list in
-- two facings with the hidden-player twin, the states of an action's hand override, and a second take of three states (suffix `_r2`) for the stock's own
-- spread. No gaits, no rows beyond the first 60 updates of each state. Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label held_pics --script tests/oracle/player_motion/held_pics_suite.lua --seconds 5400
Pz.suite = true
Pz.heldGaits = {}
Pz.heldZoom = 0.5
Pz.dofile("held_items.lua")
Pz.log({ ev = "section_done", file = "held_items.lua" })
Pz.heldTagSuffix = "_r2"
Pz.heldStates = { bat = true, handgun = true, bag_duffel = true, act_eat_apple = true }
Pz.dofile("held_items.lua")
Pz.log({ ev = "section_done", file = "held_items.lua repeat" })
Pz.done()
