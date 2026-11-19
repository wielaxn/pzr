-- One client session for the second round of weapon probes of the stock (GUN-1, GUN-2, GUN-3 shots, MELEE-1 and MELEE-2 swings, the bag menu trace, the traversal drops): the client
-- lock is contended, so they run in one batch. Each BLOCK is a thread of its own (a Lua error ends that block only; a pcall around code that waits fails in this runtime: a coroutine
-- cannot yield inside pcall). The drop probe sits in tests/oracle/traversal and is copied next to the script with --extra-lua. Run (the pilot with a few cases per cell is wpn2_pilot_suite.lua; run it with --label wpn2_pilot):
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn2_pilot --script tests/oracle/weapons/wpn2_pilot_suite.lua \
--     --extra-lua tests/oracle/traversal/drop_probe.lua --seconds 12000
Pz.suite = true
local function part(name, setup)
	Pz.log({ ev = "suite_part", name = name, state = "start" })
	local co = Pz.spawn(function() if setup then setup() end Pz.dofile(name) end)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "suite_part", name = name, state = "end" })
end
local function reset() Pz.key("ctrl", false) Pz.noGod = false Pz.call(Pz.player(), "setGodMod", true) Pz.track({}) end
local function gun(block, n) part("gun_shots.lua", function() Pz.g2 = { n = n or 40, blocks = { block } } end) reset() end
local function melee(block, extra) part("melee_runs.lua", function() Pz.m1 = { n = 16, ringN = 2, kindN = 150, blocks = { block } } end) reset() end
for _, b in ipairs({ "cursor", "line", "options", "gun1", "noise" }) do gun(b, 2) end
for _, b in ipairs({ "hitidx", "pain", "kind", "floor", "delays" }) do part("melee_runs.lua", function() Pz.m1 = { n = 2, ringN = 1, kindN = 3, blocks = { b } } end) reset() end
part("bag_menu_trace.lua") reset()
part("drop_probe.lua", function() DP_WANT = 2 DP_TRIES = 6 DP_FALLS = 1 DP_SPRINT = 3 DP_LEVELS = { 0 } end) reset()
Pz.done()
