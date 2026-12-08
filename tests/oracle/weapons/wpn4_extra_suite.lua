-- WPN-PROBE-SHOVE-1 (2026-11-22): the stomp's edges between the steps of the reach block (96 stomps) (about 5 minutes). Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn4_extra --script tests/oracle/weapons/wpn4_extra_suite.lua --lock-wait 21600 --seconds 9000
Pz.suite = true
local function part(name, setup)
	Pz.log({ ev = "suite_part", name = name, state = "start" })
	local co = Pz.spawn(function() if setup then setup() end Pz.dofile(name) end)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "suite_part", name = name, state = "end" })
end
local function reset() Pz.key("ctrl", false) Pz.noGod = false Pz.call(Pz.player(), "setGodMod", true) Pz.track({}) end
for _, b in ipairs({ "stompedge" }) do
	part("shove_runs.lua", function() Pz.sh = { n = 100, edgeN = 6, blocks = { b } } end)
	reset()
end
Pz.done()
