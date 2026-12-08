-- Pilot of wpn3_xp_suite.lua: 3 swings per weapon, 12 knife swings (about 8 minutes). Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn3_pilot --script tests/oracle/weapons/wpn3_xp_pilot_suite.lua --lock-wait 21600 --seconds 3000
Pz.suite = true
local function part(name, setup)
	Pz.log({ ev = "suite_part", name = name, state = "start" })
	local co = Pz.spawn(function() if setup then setup() end Pz.dofile(name) end)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "suite_part", name = name, state = "end" })
end
local function reset() Pz.key("ctrl", false) Pz.noGod = false Pz.call(Pz.player(), "setGodMod", true) Pz.track({}) end
local function melee(block) part("melee_runs.lua", function() Pz.m1 = { n = 16, xpN = 3, kind2bN = 12, blocks = { block } } end) reset() end
for _, b in ipairs({ "xp", "xpshove", "xpstomp", "xpmulti", "xpend", "xplevel", "xpkill", "kind2b" }) do melee(b) end
Pz.done()
