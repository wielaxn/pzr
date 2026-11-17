-- The second session of the movement during timed actions (spec/sim/action-animations.md): the walk and the run with real key events (the stop rules of the
-- player update read the keys; the auto-walk of action_move.lua does not exercise them), then the auto-walk run gait again with the run option on.
-- Then the world objects' open and close frames (object_frames.lua). Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label action_keys --script tests/oracle/player_motion/action_keys_suite.lua
Pz.suite = true
Pz.actionKeys = true
Pz.actionGaits = { "walk", "run" }
Pz.dofile("action_move.lua")
Pz.log({ ev = "section_done", file = "action_move.lua keys" })
Pz.actionKeys = false
Pz.actionGaits = { "run" }
Pz.dofile("action_move.lua")
Pz.log({ ev = "section_done", file = "action_move.lua autowalk run" })
Pz.heldShots = false             -- the locomotion clips of the run gait per weapon type (the first session's auto-walk ran without the run option)
Pz.heldGaits = { "run" }
Pz.heldStates = { knife = true, bat = true, heavy = true, spear = true, handgun = true, rifle = true, bag_duffel = true }
Pz.dofile("held_items.lua")
Pz.log({ ev = "section_done", file = "held_items.lua run gait" })
Pz.heldShots = true              -- bags worn at their equip location, with pictures (the first run's worn call was a script mistake)
Pz.heldGaits = {}
Pz.heldStates = { worn_bag_back = true, worn_bag_and_held_bag = true, worn_alice_and_held_rifle = true, attach_rifle_back = true }
Pz.dofile("held_items.lua")
Pz.log({ ev = "section_done", file = "held_items.lua worn" })
Pz.dofile("object_frames.lua")       -- last: its request numbers start above the mod's own
Pz.log({ ev = "section_done", file = "object_frames.lua" })
Pz.done()
