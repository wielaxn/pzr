-- WPN-PROBE-ARMOUR-1, the dressing alone: 12,000 fresh Generic01 zombies, read and removed (about 3 minutes with the client's start). Change `armOutfit` for another outfit. Several sessions of it give the run-to-run
-- spread of the stock's dressing. Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn5_dress --script tests/oracle/weapons/wpn5_armour_dress_suite.lua --lock-wait 21600 --seconds 3000
Pz.suite = true
local function part(name, setup)
	Pz.log({ ev = "suite_part", name = name, state = "start" })
	local co = Pz.spawn(function() if setup then setup() end Pz.dofile(name) end)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "suite_part", name = name, state = "end" })
end
part("melee_runs.lua", function() Pz.m1 = { n = 16, armN = 12000, armOutfit = "Generic01", blocks = { "armdress" } } end)
Pz.done()
