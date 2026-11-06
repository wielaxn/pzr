-- Client trials, third round, part f (the renewal check: jumps at 2, 14, 17, 20 and 24 s in the same box; part e's jumps at 5.0, 6.3 and 7.7 s all turned the zombie at 10.5 s; in part b the zombie never started, its route of about 28 squares was not given; here the wall leaves the north end open and the zombie starts at the south end)
-- (original header:) Client trials, third round (spec/sim/navigation.md rules N20 to N22 and the open items of sim.nav.follow.*): the thumpable-wall ring with the wall's own flags set,
-- several zombies at a door and a wall, cognition 4 with every door-opening share, the spread of the walking speed among 12 zombies in lanes, and a long straight piece of a
-- route with the player put on the other side. Helpers: zfollow_lib.lua; navlib.lua is copied next to the scripts by `client_motion.py --extra-lua`.
local F = Pz.lib("zfollow_lib.lua")
if not F then Pz.done() return end
local trial, line, ring, corridor, pfTarget, pathId, doorWall, doorWatch = F.trial, F.line, F.ring, F.corridor, F.pfTarget, F.pathId, F.doorWall, F.doorWatch
local ox, oy, p = F.ox, F.oy, Pz.player()



-- E1 a box open to the north: east wall (west edges of column 6) and west wall (west edges of column 0) from row k to row 14, a south wall (north edges of row 15) over columns 0 to 5; the zombie inside at (3, 12), the player outside
-- on the east side at (9, 12). The route runs north out of the box (about 12 - k squares), east round the corner of the east wall and down: with k = 2 the first straight piece is about 10 squares. The path object and the
-- remaining length are logged every 15 updates (a renewed route shows as a new path object). With a jump (E2) the player is put inside the box behind the zombie, at (3.5, 13.5), after 300 + 40 j updates.
local function box(k)
    local t = {}
    for y = k, 14 do
        t[#t + 1] = { kind = "mapwall", x = 6, y = y, dir = "W" }
        t[#t + 1] = { kind = "mapwall", x = 0, y = y, dir = "W" }
    end
    for x = 0, 5 do t[#t + 1] = { kind = "mapwall", x = x, y = 15, dir = "N" } end
    return t
end
local function ewatch(z) local r = pfTarget(z) if r then r.pid = pathId(z) r.st = Pz.call(z, "getCurrentStateName") end return r end
for _, k in ipairs({ 120, 600, 840, 1020, 1200, 1440 }) do
    trial({ tag = "f_box_jump_" .. k, barrier = true, noarrive = true, things = box(2), player = { 9, 12 }, zombie = { 3, 12 }, seconds = 45, every = 15,
        stop = function(z) return Pz.n() > 0 and F.dist(z, p) < 2.5 and z:getX() < ox + 5.5 end,
        mover = function(kk, pl, ox0, oy0)
            if kk == k then pl:setX(ox0 + 3.5) pl:setY(oy0 + 13.5) Pz.log({ ev = "jump", tag = "f_box_jump_" .. k, k = kk, n = Pz.n() }) end
        end,
        watch = ewatch })
end
Pz.done()
