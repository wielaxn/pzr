-- The gun blocks of the first long session again with panic and stress held at 0 at every update, and the melee ring on both sides of the facing (the first run placed its zombies on the body's forward line and the shot line is not that line; see
-- gun_shots.lua "aimcal", which showed the game turns the aim toward a zombie near the line, so a lateral calibration means nothing). One session, each block its own thread. Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn2_gun --script tests/oracle/weapons/wpn2_gun_suite.lua --seconds 12000
Pz.suite = true
local function part(name, setup)
	Pz.log({ ev = "suite_part", name = name, state = "start" })
	local co = Pz.spawn(function() if setup then setup() end Pz.dofile(name) end)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "suite_part", name = name, state = "end" })
end
local function reset() Pz.key("ctrl", false) Pz.noGod = false Pz.call(Pz.player(), "setGodMod", true) Pz.track({}) end
local function gun(block, n) part("gun_shots.lua", function() Pz.g2 = { n = n or 30, blocks = { block } } end) reset() end
for _, b in ipairs({ "share", "lateral", "line", "options", "floor", "cursor" }) do gun(b) end
-- the melee ring again with the facing waited out and both sides of the facing (the first run placed the zombies on the left side only, the facing read 20 updates after the aim key)
-- the finer ring: the edges found by the coarse one (a swing turns into a shove between 0.8 and 1.0, the bat's reach ends between 1.4 and 1.6, its cone between 40 and 60 degrees, the shove's reach between 1.3 and 1.6 and its cone between 40 and 80)
part("melee_runs.lua", function() Pz.m1 = { n = 2, ringN = 3, dist = { 0.85, 0.9, 0.95, 1.45, 1.5, 1.55 }, ang = { 0, 45, 50, 55 }, sdist = { 1.35, 1.4, 1.45, 1.5, 1.55 }, sang = { 0, 50, 60, 70 }, blocks = { "ring" } } end)
reset()
part("melee_runs.lua", function() Pz.m1 = { n = 2, ringN = 2, ang = { -130, -100, -80, -60, -40, -20, 0, 20, 40, 60, 80, 100, 130 }, blocks = { "ring" } } end)
reset()
part("melee_runs.lua", function() Pz.m1 = { n = 16, blocks = { "hitidx" } } end)
reset()
Pz.done()
