-- Client trials, third round, part d (how long a detour the client's zombie walks:  in part b the zombie never started, its route of about 28 squares was not given; here the wall leaves the north end open and the zombie starts at the south end)
-- (original header:) Client trials, third round (spec/sim/navigation.md rules N20 to N22 and the open items of sim.nav.follow.*): the thumpable-wall ring with the wall's own flags set,
-- several zombies at a door and a wall, cognition 4 with every door-opening share, the spread of the walking speed among 12 zombies in lanes, and a long straight piece of a
-- route with the player put on the other side. Helpers: zfollow_lib.lua; navlib.lua is copied next to the scripts by `client_motion.py --extra-lua`.
local F = Pz.lib("zfollow_lib.lua")
if not F then Pz.done() return end
local trial, line, ring, corridor, pfTarget, pathId, doorWall, doorWatch = F.trial, F.line, F.ring, F.corridor, F.pfTarget, F.pathId, F.doorWall, F.doorWatch
local ox, oy, p = F.ox, F.oy, Pz.player()



-- D1 how long a detour the client's zombie walks: a wall along column 6 from row k to row 13 (open at the north end), the zombie at (3, 12) on the west side, the player at (11, 12) on the east side; the detour is
-- about 2 (13 - k) + 8 squares (k = 11: 12, k = 8: 18, k = 5: 24, k = 2: 30). The trial ends 5 s after the zombie is east of the wall, or after 45 s. The zombie's path object and remaining length are logged every 15 updates.
local function dwatch(z) local r = pfTarget(z) if r then r.pid = pathId(z) r.st = Pz.call(z, "getCurrentStateName") end return r end
for _, k in ipairs({ 11, 9, 7, 6, 5, 4, 3, 2 }) do
    trial({ tag = "d1_detour_k" .. k, barrier = true, things = line("mapwall", 6, k, 13), player = { 11, 12 }, zombie = { 3, 12 }, seconds = 45, after = 300, every = 15, watch = dwatch })
end
Pz.done()
