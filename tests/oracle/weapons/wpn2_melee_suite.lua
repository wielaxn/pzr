-- The melee blocks of wpn2_rest_suite.lua again with the arm pain and the stiffness reset before each swing, each weapon's own distance and the reach per weapon (ringw); the first run's damage rows were cut by the pain that swinging builds up: the client
-- lock is contended, so they run in one batch. Each BLOCK is a thread of its own (a Lua error ends that block only; a pcall around code that waits fails in this runtime: a coroutine
-- cannot yield inside pcall). The drop probe sits in tests/oracle/traversal and is copied next to the script with --extra-lua. Run (full; the pilot is wpn2_pilot_suite.lua):
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn2_rest --script tests/oracle/weapons/wpn2_rest_suite.lua \
--     --extra-lua tests/oracle/traversal/drop_probe.lua --seconds 7200
Pz.suite = true
local function part(name, setup)
	Pz.log({ ev = "suite_part", name = name, state = "start" })
	local co = Pz.spawn(function() if setup then setup() end Pz.dofile(name) end)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "suite_part", name = name, state = "end" })
end
local function reset() Pz.key("ctrl", false) Pz.noGod = false Pz.call(Pz.player(), "setGodMod", true) Pz.track({}) end
local function gun(block, n) part("gun_shots.lua", function() Pz.g2 = { n = n or 40, blocks = { block } } end) reset() end
local function melee(block, extra) part("melee_runs.lua", function() Pz.m1 = { n = 16, ringN = 2, kindN = 100, blocks = { block } } end) reset() end
for _, b in ipairs({ "ringw", "dmg", "hitidx", "pain", "kind" }) do melee(b) end
Pz.done()
