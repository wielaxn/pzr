-- One client session for WPN-PROBE-EQUIP and the held-items rows the weapon work left open (queue WPN-PROBE-EQUIP; QUESTIONS WPN-2 and WPN-3): the pane menu, the
-- queue of each entry and the live update count (wpn_equip.lua), then the bucket and paint can states and the two punch flags (held_items.lua with the
-- states filter; no pictures, no gaits). A start of the stock client costs minutes and 4 GB, so both run in one session. Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn_equip --script tests/oracle/player_motion/wpn_equip_suite.lua
Pz.suite = true
Pz.dofile("wpn_equip.lua")
Pz.log({ ev = "section_done", file = "wpn_equip.lua" })
Pz.heldShots = false
Pz.heldGaits = {}
Pz.heldStates = { bare = true, knife = true, onehand = true, bat = true, bat_one_hand = true, handgun = true, throw = true, bag_duffel = true, bag_duffel_both = true,
	drainable_torch = true, petrolcan = true, two_items = true, pistol_torch = true, secondary_only = true, paint_primary = true, paint_both = true, paint_secondary = true,
	concrete_primary = true, concrete_both = true, bucket_empty_primary = true, bucket_empty_both = true, paint_and_hammer = true }
Pz.dofile("held_items.lua")
Pz.log({ ev = "section_done", file = "held_items.lua" })
Pz.done()
