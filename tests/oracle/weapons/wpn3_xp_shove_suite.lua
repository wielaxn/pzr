-- WPN-PROBE-XP-1, second session (2026-11-22): the shove and the stomp blocks of wpn3_xp_suite.lua again with the weapon argument of OnHitZombie and OnWeaponHitCharacter in the event text
-- (the first session did not log it). About 6 minutes. Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn3_xp_b --script tests/oracle/weapons/wpn3_xp_shove_suite.lua --lock-wait 21600 --seconds 3000
Pz.suite = true
local function part(name, setup)
	Pz.log({ ev = "suite_part", name = name, state = "start" })
	local co = Pz.spawn(function() if setup then setup() end Pz.dofile(name) end)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "suite_part", name = name, state = "end" })
end
local function reset() Pz.key("ctrl", false) Pz.noGod = false Pz.call(Pz.player(), "setGodMod", true) Pz.track({}) end
local function melee(block) part("melee_runs.lua", function() Pz.m1 = { n = 16, blocks = { block } } end) reset() end
for _, b in ipairs({ "xpshove", "xpstomp" }) do melee(b) end
Pz.done()
