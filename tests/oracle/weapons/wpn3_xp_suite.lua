-- WPN-PROBE-XP-1 and WPN-PROBE-MELEE-2b on the stock client (2026-11-22): the experience each melee swing awards, the events of a hit with their arguments, and 300 knife swings.
-- One session, each BLOCK a thread of its own (a Lua error ends that block only). Run (about 40 minutes):
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn3_xp --script tests/oracle/weapons/wpn3_xp_suite.lua --lock-wait 21600 --seconds 9000
-- Pilot: wpn3_xp_pilot_suite.lua.
Pz.suite = true
local function part(name, setup)
	Pz.log({ ev = "suite_part", name = name, state = "start" })
	local co = Pz.spawn(function() if setup then setup() end Pz.dofile(name) end)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "suite_part", name = name, state = "end" })
end
local function reset() Pz.key("ctrl", false) Pz.noGod = false Pz.call(Pz.player(), "setGodMod", true) Pz.track({}) end
local function melee(block) part("melee_runs.lua", function() Pz.m1 = { n = 16, blocks = { block } } end) reset() end
for _, b in ipairs({ "xp", "xpshove", "xpstomp", "xpmulti", "xpend", "xplevel", "xpkill", "kind2b" }) do melee(b) end
Pz.done()
