-- The door part of menus_client.lua alone (a rerun after the lock flags were set in the right order).
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wi-menus4 --script tests/oracle/world_interaction/menus_doors_client.lua
Pz.wiOnly = { doors = true }
Pz.dofile("menus_client.lua")
