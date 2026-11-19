-- What a failed roll does (sandbox FirearmUseDamageChance 1, 2, 3), the pistol at Aiming 0 at 3 tiles (57 percent hits). Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --lock-wait 21600 --label wpn2_gun_c --script tests/oracle/weapons/wpn2_gun_c_suite.lua --seconds 3000
Pz.suite = true
Pz.log({ ev = "suite_part", name = "gun_shots.lua", state = "start" })
Pz.g2 = { n = 40, blocks = { "options" } }
Pz.dofile("gun_shots.lua")
Pz.log({ ev = "suite_part", name = "gun_shots.lua", state = "end" })
Pz.done()
