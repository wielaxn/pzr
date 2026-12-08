-- WPN-PROBE-SHOVE-1 (2026-11-22): the stomp (600 stomps: Strength 0, 5 and 10, shod and barefoot) and the knife close kill (1000 clicks inside the minimum range, 0, 1 and 2 chasers) (about 60 minutes). Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn4_stomp_knife --script tests/oracle/weapons/wpn4_stomp_knife_suite.lua --lock-wait 21600 --seconds 9000
Pz.suite = true
local function part(name, setup)
	Pz.log({ ev = "suite_part", name = name, state = "start" })
	local co = Pz.spawn(function() if setup then setup() end Pz.dofile(name) end)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "suite_part", name = name, state = "end" })
end
local function reset() Pz.key("ctrl", false) Pz.noGod = false Pz.call(Pz.player(), "setGodMod", true) Pz.track({}) end
for _, b in ipairs({ "stomp", "stompreach", "knife", "geomlook" }) do
	part("shove_runs.lua", function() Pz.sh = { n = 100, knifeN = 100, blocks = { b } } end)
	reset()
end
Pz.done()
