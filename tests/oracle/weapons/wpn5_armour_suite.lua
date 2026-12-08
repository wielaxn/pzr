-- WPN-PROBE-ARMOUR-1 on the stock client (2026-11-22): the zombie's worn garments, holes and per-part defense (12,000 fresh Generic01 zombies), the bat's damage at 100
-- dressed and 100 naked zombies. One session, each BLOCK a thread of its own. Run (about 25 minutes):
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn5_armour --script tests/oracle/weapons/wpn5_armour_suite.lua --lock-wait 21600 --seconds 6000
-- Pilot: wpn5_armour_pilot_suite.lua. Report: python3 tests/oracle/weapons/wpn5_armour_report.py RUN
Pz.suite = true
local function part(name, setup)
	Pz.log({ ev = "suite_part", name = name, state = "start" })
	local co = Pz.spawn(function() if setup then setup() end Pz.dofile(name) end)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "suite_part", name = name, state = "end" })
end
local function reset() Pz.key("ctrl", false) Pz.noGod = false Pz.call(Pz.player(), "setGodMod", true) Pz.track({}) end
local function melee(block) part("melee_runs.lua", function() Pz.m1 = { n = 16, armN = 12000, armSwingN = 100, blocks = { block } } end) reset() end
for _, b in ipairs({ "armdress", "armdressed", "armnaked" }) do melee(b) end
Pz.done()
