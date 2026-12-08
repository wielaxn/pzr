-- WPN-PROBE-SHOVE-1 (2026-11-22): the shove cells of combat_geometry.lua with the real shove key (162 shoves) and the fine edges (512 shoves, hands empty and the bat in the hands) (about 25 minutes). Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn4_geom --script tests/oracle/weapons/wpn4_geom_suite.lua --lock-wait 21600 --seconds 9000
Pz.suite = true
local function part(name, setup)
	Pz.log({ ev = "suite_part", name = name, state = "start" })
	local co = Pz.spawn(function() if setup then setup() end Pz.dofile(name) end)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "suite_part", name = name, state = "end" })
end
local function reset() Pz.key("ctrl", false) Pz.noGod = false Pz.call(Pz.player(), "setGodMod", true) Pz.track({}) end
for _, b in ipairs({ "geom", "geomfine" }) do
	part("shove_runs.lua", function() Pz.sh = { n = 100, gridN = 2, fineN = 2, blocks = { b } } end)
	reset()
end
Pz.done()
