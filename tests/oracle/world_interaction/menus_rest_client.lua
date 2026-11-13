-- The parts of menus_client.lua that add the loot window's list to the container, floor and corpse cases and the parts the first runs did not reach (generator, window
-- without a curtain, pointer picks): sets the part list and runs the same script.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wi-menus3 --script tests/oracle/world_interaction/menus_rest_client.lua
Pz.wiOnly = { containers = true, floor = true, corpse = true, generator = true, picks = true, plainwindow = true }
Pz.dofile("menus_client.lua")
