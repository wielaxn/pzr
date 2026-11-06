-- Client trials, third round (spec/sim/navigation.md rules N20 to N22 and the open items of sim.nav.follow.*): the thumpable-wall ring with the wall's own flags set,
-- several zombies at a door and a wall, cognition 4 with every door-opening share, the spread of the walking speed among 12 zombies in lanes, and a long straight piece of a
-- route with the player put on the other side. Helpers: zfollow_lib.lua; navlib.lua is copied next to the scripts by `client_motion.py --extra-lua`.
local F = Pz.lib("zfollow_lib.lua")
if not F then Pz.done() return end
local trial, line, ring, corridor, pfTarget, pathId, doorWall, doorWatch = F.trial, F.line, F.ring, F.corridor, F.pfTarget, F.pathId, F.doorWall, F.doorWatch
local ox, oy, p = F.ox, F.oy, Pz.player()
local function wallState(sx, sy)
    local sq = getCell():getGridSquare(ox + sx, oy + sy, 0)
    local out = {}
    local objs = sq:getObjects()
    for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        if tostring(o):find("IsoThumpable") then out[#out + 1] = { h = Pz.call(o, "getHealth"), t = Pz.call(o, "isThumpable") } end
    end
    return out
end
local function ringWatch(z, all)
    local w = { st = Pz.call(z, "getCurrentStateName"), thump = Pz.call(z, "getThumpTarget") ~= nil, zx = z:getX(), zy = z:getY(), n = #all }
    local hit = 0
    for _, zz in ipairs(all) do if Pz.call(zz, "getThumpTarget") ~= nil then hit = hit + 1 end end
    w.thumping = hit
    local ws = wallState(8, 3)
    if ws[1] then w.wall_h = ws[1].h w.wall_thumpable = ws[1].t end
    return w
end
local function ringThings(extra) return ring("wall", 8, 3, 3, 3, extra) end
-- R1 the ring of walls as the route probes build them (flags left at the piece's defaults), one zombie, 60 s
trial({ tag = "r1_ring_default", noarrive = true, things = ringThings(), player = { 9, 4 }, zombie = { 2, 4 }, seconds = 60, every = 30, watch = ringWatch })
-- R2 the same ring with the wall's own can-be-hit flag set and a health of 300
trial({ tag = "r2_ring_flag", noarrive = true, things = ringThings({ thumpable = true, health = 300 }), player = { 9, 4 }, zombie = { 2, 4 }, seconds = 90, every = 30, watch = ringWatch })
-- R3 three zombies, flag set, health 300
trial({ tag = "r3_ring_flag_3z", noarrive = true, things = ringThings({ thumpable = true, health = 300 }), player = { 9, 4 }, zombie = { 2, 4 }, extra = { { 2, 6 }, { 2, 2 } }, seconds = 90, every = 30, watch = ringWatch })
-- R4 cognition 1 and 4 (with the whole door-opening share), flag set
trial({ tag = "r4_ring_flag_cog1", cognition = 1, noarrive = true, things = ringThings({ thumpable = true, health = 300 }), player = { 9, 4 }, zombie = { 2, 4 }, seconds = 60, every = 30, watch = ringWatch })
Pz.set("ZombieLore.DoorOpeningPercentage", 100)
trial({ tag = "r5_ring_flag_cog4", cognition = 4, noarrive = true, things = ringThings({ thumpable = true, health = 300 }), player = { 9, 4 }, zombie = { 2, 4 }, seconds = 60, every = 30, watch = ringWatch })
-- D1 to D3 doors with cognition 4 and every zombie able to open doors; closed unlocked, locked; three zombies at a closed unlocked door (default cognition afterwards)
trial({ tag = "d1_door_cog4_100", cognition = 4, barrier = true, things = doorWall(false, false), player = { 9, 5 }, zombie = { 3, 5 }, seconds = 60, every = 15, watch = doorWatch })
trial({ tag = "d2_door_locked_cog4_100", cognition = 4, barrier = true, things = doorWall(false, true), player = { 9, 5 }, zombie = { 3, 5 }, seconds = 60, every = 15, watch = doorWatch })
Pz.set("ZombieLore.DoorOpeningPercentage", 0)
trial({ tag = "d3_door_3z", barrier = true, things = doorWall(false, false), player = { 9, 5 }, zombie = { 3, 4 }, extra = { { 3, 5 }, { 3, 6 } }, seconds = 90, every = 15, watch = doorWatch })
-- S1 the walking speed of 12 zombies, each in its own lane of an open arena (straight walk to the standing player), stock speed option; positions are recorded at every update
local lanes, extra = {}, {}
for i = 0, 11 do extra[#extra + 1] = { 1, i + 1 } end
trial({ tag = "s1_lanes_open", noarrive = true, things = {}, player = { 13, 13 }, zombie = { 1, 0 }, extra = extra, seconds = 25 })
-- S2 the corridor of rule N16 (one right-angle corner): 4 zombies one after the other on the same route
local path = {}
for x = 1, 8 do path[#path + 1] = { x, 2 } end
for y = 3, 10 do path[#path + 1] = { 8, y } end
for rep = 1, 4 do trial({ tag = "s2_corner_" .. rep, things = corridor(path), player = { 8, 10 }, zombie = { 1, 2 }, seconds = 40 }) end
-- L1 a long straight piece: a wall along column 6 from row 0 to row 12 (open only at the south end), the zombie on the north-west going south along it, the player on the east
-- side; the player is put on the north-west corner after 200 + 40 j updates (j = 0, 2, 4); the turn of the zombie is read from its positions
for _, j in ipairs({ 0, 2, 4 }) do
    trial({ tag = "l1_longpiece_" .. j, barrier = true, noarrive = true, things = line("mapwall", 6, 0, 12), player = { 9, 1 }, zombie = { 3, 0 }, seconds = 60, every = 1,
        stop = function(z) return F.dist(z, p) < 2.5 end,
        mover = function(k, pl, ox0, oy0)
            if k == 200 + 40 * j then pl:setX(ox0 + 1.5) pl:setY(oy0 + 0.5) Pz.log({ ev = "jump", tag = "l1_longpiece_" .. j, k = k, n = Pz.n() }) end
        end,
        watch = function(z) return { zx = z:getX(), zy = z:getY(), st = Pz.call(z, "getCurrentStateName") } end })
end
Pz.done()
