-- Client trials, third round, part c (the long straight piece again: in part b the zombie never started, its route of about 28 squares was not given; here the wall leaves the north end open and the zombie starts at the south end)
-- (original header:) Client trials, third round (spec/sim/navigation.md rules N20 to N22 and the open items of sim.nav.follow.*): the thumpable-wall ring with the wall's own flags set,
-- several zombies at a door and a wall, cognition 4 with every door-opening share, the spread of the walking speed among 12 zombies in lanes, and a long straight piece of a
-- route with the player put on the other side. Helpers: zfollow_lib.lua; navlib.lua is copied next to the scripts by `client_motion.py --extra-lua`.
local F = Pz.lib("zfollow_lib.lua")
if not F then Pz.done() return end
local trial, line, ring, corridor, pfTarget, pathId, doorWall, doorWatch = F.trial, F.line, F.ring, F.corridor, F.pfTarget, F.pathId, F.doorWall, F.doorWatch
local ox, oy, p = F.ox, F.oy, Pz.player()


-- L2 a long straight piece: a wall along column 6 from row 2 to row 13 (open at the north end, rows 0 and 1), the zombie at the south end on the west side (3, 12), the player on the east side (9, 12):
-- the route runs about 10 squares north before it turns round the wall. The path object and the remaining length are logged every 15 updates (a renewed route shows as a new path object); after 300 + 40 j
-- updates (j = 0, 2, 4) the player is put at the south-west corner (1.5, 13.5), behind the zombie; the turn of the zombie is read from its positions.
local function l2watch(z) local r = pfTarget(z) if r then r.pid = pathId(z) r.st = Pz.call(z, "getCurrentStateName") end return r end
trial({ tag = "l2_nojump", barrier = true, noarrive = true, things = line("mapwall", 6, 2, 13), player = { 9, 12 }, zombie = { 3, 12 }, seconds = 30, every = 15, stop = function(z) return F.dist(z, p) < 2.5 end, watch = l2watch })
for _, j in ipairs({ 0, 2, 4 }) do
    trial({ tag = "l2_longpiece_" .. j, barrier = true, noarrive = true, things = line("mapwall", 6, 2, 13), player = { 9, 12 }, zombie = { 3, 12 }, seconds = 45, every = 15,
        stop = function(z) return F.dist(z, p) < 2.5 end,
        mover = function(k, pl, ox0, oy0)
            if k == 300 + 40 * j then pl:setX(ox0 + 1.5) pl:setY(oy0 + 13.5) Pz.log({ ev = "jump", tag = "l2_longpiece_" .. j, k = k, n = Pz.n() }) end
        end,
        watch = l2watch })
end
Pz.done()
