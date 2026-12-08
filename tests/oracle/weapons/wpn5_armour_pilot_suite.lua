-- Pilot of wpn5_armour_suite.lua: 60 zombies and 4 swings of each kind. Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn5_pilot --script tests/oracle/weapons/wpn5_armour_pilot_suite.lua --lock-wait 21600 --seconds 1500
Pz.suite = true
local function part(name, setup)
	Pz.log({ ev = "suite_part", name = name, state = "start" })
	local co = Pz.spawn(function() if setup then setup() end Pz.dofile(name) end)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "suite_part", name = name, state = "end" })
end
local function reset() Pz.key("ctrl", false) Pz.noGod = false Pz.call(Pz.player(), "setGodMod", true) Pz.track({}) end
local function melee(block) part("melee_runs.lua", function() Pz.m1 = { n = 16, armN = 60, armSwingN = 4, blocks = { block } } end) reset() end
for _, b in ipairs({ "armdress", "armdressed", "armnaked" }) do melee(b) end
Pz.done()
