-- WPN-PROBE-SHOVE-1 pilot (2026-11-22): every block with a few swings (about 12 minutes). Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn4_pilot --script tests/oracle/weapons/wpn4_shove_pilot_suite.lua --lock-wait 21600 --seconds 3000
Pz.suite = true
local function part(name, setup)
	Pz.log({ ev = "suite_part", name = name, state = "start" })
	local co = Pz.spawn(function() if setup then setup() end Pz.dofile(name) end)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "suite_part", name = name, state = "end" })
end
local function reset() Pz.key("ctrl", false) Pz.noGod = false Pz.call(Pz.player(), "setGodMod", true) Pz.track({}) end
local function run(block, extra)
	part("shove_runs.lua", function() Pz.sh = { n = 3, multiN = 2, knifeN = 3, gridN = 1, fineN = 1, gdist = { 0.8, 1.5 }, gdeg = { 0, 60 }, blocks = { block } } end)
	reset()
end
for _, b in ipairs({ "shove", "shovemulti", "stomp", "knife", "geom", "geomfine" }) do run(b) end
Pz.done()
