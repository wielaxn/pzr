-- WPN-PROBE-SHOVE-1 (2026-11-22): the shove (1080 shoves of the real shove key at a standing zombie 0.8 tiles ahead: Strength 0, 5 and 10, hands empty and the bat in both hands, the zombie facing the player, across and away) and the shove at three zombies (about 45 minutes). Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn4_shove --script tests/oracle/weapons/wpn4_shove_suite.lua --lock-wait 21600 --seconds 9000
Pz.suite = true
local function part(name, setup)
	Pz.log({ ev = "suite_part", name = name, state = "start" })
	local co = Pz.spawn(function() if setup then setup() end Pz.dofile(name) end)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "suite_part", name = name, state = "end" })
end
local function reset() Pz.key("ctrl", false) Pz.noGod = false Pz.call(Pz.player(), "setGodMod", true) Pz.track({}) end
for _, b in ipairs({ "shove", "shovemulti" }) do
	part("shove_runs.lua", function() Pz.sh = { n = 100, multiN = 10, blocks = { b } } end)
	reset()
end
Pz.done()
