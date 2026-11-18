-- One client session for the weapon probes of the stock (queue WPN-PROBE-EQUIP, WPN-PROBE-MELEE-3, WPN-PROBE-GUN-4; the client lock is contended, so they run in one
-- batch). Each part runs as a thread of its own, so a Lua error in one part ends that part only. Run (the first two files are copied next to the script):
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn_probes --script tests/oracle/weapons/wpn_probes_suite.lua \
--     --extra-lua tests/oracle/player_motion/wpn_equip.lua --seconds 3000
Pz.suite = true
local function part(name, setup)
	Pz.log({ ev = "suite_part", name = name, state = "start" })
	local co = Pz.spawn(function() if setup then setup() end Pz.dofile(name) end)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "suite_part", name = name, state = "end" })
end
part("melee_timing.lua")
part("gun_reload.lua")
part("weapon_leave.lua")
Pz.done()
