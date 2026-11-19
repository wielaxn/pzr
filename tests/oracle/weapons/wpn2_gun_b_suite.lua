-- The weather check of the pistol's reach, the pointer's world line, and the lateral width on both sides (wpn2_gun_suite.lua showed the pistol at Aiming 0 hit at 1 to 2 tiles, 57 percent at 3 and never at 4 to 12 with panic and stress 0). Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --lock-wait 21600 --label wpn2_gun_b --script tests/oracle/weapons/wpn2_gun_b_suite.lua --seconds 3600
Pz.suite = true
local function part(name, setup)
	Pz.log({ ev = "suite_part", name = name, state = "start" })
	local co = Pz.spawn(function() if setup then setup() end Pz.dofile(name) end)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "suite_part", name = name, state = "end" })
end
local function reset() Pz.key("ctrl", false) Pz.noGod = false Pz.call(Pz.player(), "setGodMod", true) Pz.track({}) end
part("gun_shots.lua", function() Pz.g2 = { n = 30, blocks = { "weather" } } end)
reset()
part("gun_shots.lua", function() Pz.g2 = { n = 30, blocks = { "cursor2" } } end)
reset()
part("gun_shots.lua", function() Pz.g2 = { n = 12, blocks = { "lateral" } } end)
reset()
Pz.done()
