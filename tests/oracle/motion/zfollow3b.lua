-- Client trials, third round, part b (the lane, corner and long-piece trials of zfollow3.lua again with the player kept alive: the 12 lane zombies killed it the first time)
-- (original header:) Client trials, third round (spec/sim/navigation.md rules N20 to N22 and the open items of sim.nav.follow.*): the thumpable-wall ring with the wall's own flags set,
-- several zombies at a door and a wall, cognition 4 with every door-opening share, the spread of the walking speed among 12 zombies in lanes, and a long straight piece of a
-- route with the player put on the other side. Helpers: zfollow_lib.lua; navlib.lua is copied next to the scripts by `client_motion.py --extra-lua`.
local F = Pz.lib("zfollow_lib.lua")
if not F then Pz.done() return end
local trial, line, ring, corridor, pfTarget, pathId, doorWall, doorWatch = F.trial, F.line, F.ring, F.corridor, F.pfTarget, F.pathId, F.doorWall, F.doorWatch
local ox, oy, p = F.ox, F.oy, Pz.player()

local extra = {}
for i = 0, 11 do extra[#extra + 1] = { 1, i + 1 } end
-- S1 the walking speed of 13 zombies, each in its own lane of an open arena; the trial ends after 14 s, before the nearest one is within reach of the player
trial({ tag = "s1_lanes_open", noarrive = true, things = {}, player = { 13, 13 }, zombie = { 1, 0 }, extra = extra, seconds = 14 })
-- S2 the corridor of rule N16 (one right-angle corner): 4 zombies one after the other on the same route
local path = {}
for x = 1, 8 do path[#path + 1] = { x, 2 } end
for y = 3, 10 do path[#path + 1] = { 8, y } end
for rep = 1, 4 do trial({ tag = "s2_corner_" .. rep, things = corridor(path), player = { 8, 10 }, zombie = { 1, 2 }, seconds = 40 }) end
-- L1 a long straight piece: a wall along column 6 from row 0 to row 12 (open only at the south end), the zombie on the north-west going south along it, the player on the east
-- side; the player is put on the north-west corner after 200 + 40 j updates (j = 0, 2, 4)
for _, j in ipairs({ 0, 2, 4 }) do
    trial({ tag = "l1_longpiece_" .. j, barrier = true, noarrive = true, things = line("mapwall", 6, 0, 12), player = { 9, 1 }, zombie = { 3, 0 }, seconds = 60, every = 1,
        stop = function(z) return F.dist(z, p) < 2.5 end,
        mover = function(k, pl, ox0, oy0)
            if k == 200 + 40 * j then pl:setX(ox0 + 1.5) pl:setY(oy0 + 0.5) Pz.log({ ev = "jump", tag = "l1_longpiece_" .. j, k = k, n = Pz.n() }) end
        end,
        watch = function(z) return { zx = z:getX(), zy = z:getY(), st = Pz.call(z, "getCurrentStateName") } end })
end

-- D4 to D6: a closed door with its lock explicitly taken off at the first update (the lock state read back is logged); stock cognition, cognition 4 with every door-opening share, and three zombies
local function unlock(k, pl, ox0, oy0)
    if k == 2 then
        local sq = getCell():getGridSquare(ox0 + 6, oy0 + 5, 0)
        local objs = sq:getObjects()
        for i = 0, objs:size() - 1 do
            local o = objs:get(i)
            if tostring(o):find("IsoDoor") then
                local before = Pz.call(o, "isLocked")
                Pz.call(o, "setLocked", false)
                Pz.log({ ev = "unlock", before = before, after = Pz.call(o, "isLocked"), open = Pz.call(o, "IsOpen"), n = Pz.n() })
            end
        end
    end
end
trial({ tag = "d4_door_unlocked_cog3", barrier = true, things = doorWall(false, false), player = { 9, 5 }, zombie = { 3, 5 }, seconds = 60, every = 30, watch = doorWatch, mover = unlock })
Pz.set("ZombieLore.DoorOpeningPercentage", 100)
trial({ tag = "d5_door_unlocked_cog4_100", cognition = 4, barrier = true, things = doorWall(false, false), player = { 9, 5 }, zombie = { 3, 5 }, seconds = 60, every = 30, watch = doorWatch, mover = unlock })
trial({ tag = "d6_door_unlocked_3z_cog4_100", cognition = 4, barrier = true, things = doorWall(false, false), player = { 9, 5 }, zombie = { 3, 4 }, extra = { { 3, 5 }, { 3, 6 } }, seconds = 60, every = 30, watch = doorWatch, mover = unlock })
Pz.set("ZombieLore.DoorOpeningPercentage", 0)
Pz.done()
