-- How a zombie follows a route (spec/sim/navigation.md rules N16 on): trials of zombies walking small built arenas to the standing player. The helpers are in
-- zfollow_lib.lua; navlib.lua (the builder shared with the server probes, in tests/oracle/zombies) is copied next to the scripts by `client_motion.py --extra-lua`.
local F = Pz.lib("zfollow_lib.lua")
if not F then Pz.done() return end
local trial, line, ring, corridor, pfTarget, pathId, doorWall, doorWatch = F.trial, F.line, F.ring, F.corridor, F.pfTarget, F.pathId, F.doorWall, F.doorWatch
local ox, oy, p = F.ox, F.oy, Pz.player()
-- T1 open ground baseline
trial({ tag = "t01_open", things = {}, player = { 12, 7 }, zombie = { 1, 7 }, seconds = 30 })
-- T2 corridor with one corner: east along row 2 to column 8, south to row 10
local path = {}
for x = 1, 8 do path[#path + 1] = { x, 2 } end
for y = 3, 10 do path[#path + 1] = { 8, y } end
trial({ tag = "t02_corner", things = corridor(path), player = { 8, 10 }, zombie = { 1, 2 }, seconds = 40 })
-- T3 round the tip of a wall of 7 edges (open ground)
trial({ barrier = true, tag = "t03_walltip", things = line("mapwall", 6, 2, 8), player = { 9, 5 }, zombie = { 3, 5 }, seconds = 30 })
-- T4 a closed unlocked door in a wall line
trial({ barrier = true, tag = "t04_door_closed", things = (function() local t = line("mapwall", 6, 0, 13) t[6] = { kind = "doorfull", x = 6, y = 5, dir = "W", open = false } return t end)(), player = { 9, 5 }, zombie = { 3, 5 }, seconds = 40,
    watch = function(z) return nil end })
-- T5 an open door
trial({ barrier = true, tag = "t05_door_open", things = (function() local t = line("mapwall", 6, 0, 13) t[6] = { kind = "doorfull", x = 6, y = 5, dir = "W", open = true } return t end)(), player = { 9, 5 }, zombie = { 3, 5 }, seconds = 30 })
-- T6 a locked door: record the door's health every 15 updates
local lockedDoor
trial({ barrier = true, tag = "t06_door_locked", things = (function() local t = line("mapwall", 6, 0, 13) t[6] = { kind = "doorfull", x = 6, y = 5, dir = "W", open = false, locked = true } return t end)(), player = { 9, 5 }, zombie = { 3, 5 }, seconds = 60,
    watch = function(z)
        local sq = getCell():getGridSquare(ox + 6, oy + 5, 0)
        local objs = sq:getObjects()
        for i = 0, objs:size() - 1 do
            local o = objs:get(i)
            if tostring(o):find("IsoDoor") then return { door_health = Pz.call(o, "getHealth"), door_open = Pz.call(o, "IsOpen"), door_locked = Pz.call(o, "isLocked"), thump = Pz.call(z, "getThumpTarget") ~= nil, zx = z:getX() } end
        end
        return { door_gone = true, zx = z:getX() }
    end,
    stop = function(z) return false end })
-- T7 windows: closed, locked, smashed (a window in a wall line)
for _, st in ipairs({ "closed", "locked", "smashed", "open" }) do
    trial({ barrier = true, tag = "t07_window_" .. st, things = (function() local t = line("mapwall", 6, 0, 13) t[6] = { kind = "windowfull", x = 6, y = 5, dir = "W", state = st } return t end)(), player = { 9, 5 }, zombie = { 3, 5 }, seconds = 90,
        watch = function(z)
            local sq = getCell():getGridSquare(ox + 6, oy + 5, 0)
            local objs = sq:getObjects()
            for i = 0, objs:size() - 1 do
                local o = objs:get(i)
                if tostring(o):find("IsoWindow") then return { win_health = Pz.call(o, "getHealth"), win_smashed = Pz.call(o, "isSmashed"), win_open = Pz.call(o, "IsOpen"), zx = z:getX(), thump = Pz.call(z, "getThumpTarget") ~= nil } end
            end
        end })
end
-- T8 fences: a low fence across the whole arena width, a tall fence line, a broken fence line
trial({ barrier = true, tag = "t08_lowfence", things = line("lowfence", 6, 0, 13), player = { 9, 5 }, zombie = { 3, 5 }, seconds = 40 })
trial({ barrier = true, tag = "t08_brokenfence", things = line("brokenfence", 6, 0, 13), player = { 9, 5 }, zombie = { 3, 5 }, seconds = 40 })
trial({ barrier = true, tag = "t08_tallfence_k6", things = line("tallfence", 6, 0, 13), player = { 9, 5 }, zombie = { 3, 5 }, seconds = 40 })
-- T9 no route: player in a sealed ring of map walls, of tall fences, of thumpable walls
trial({ tag = "t09_ring_mapwall", things = ring("mapwall", 8, 3, 3, 3), player = { 9, 4 }, zombie = { 2, 4 }, seconds = 45 })
trial({ tag = "t09_ring_tallfence", things = ring("tallfence", 8, 3, 3, 3), player = { 9, 4 }, zombie = { 2, 4 }, seconds = 45 })
trial({ tag = "t09_ring_thump", noarrive = true, things = ring("wall", 8, 3, 3, 3), player = { 9, 4 }, zombie = { 2, 4 }, seconds = 150, every = 30,
    watch = function(z) return { thump = Pz.call(z, "getThumpTarget") ~= nil, zx = z:getX(), zy = z:getY(), st = Pz.call(z, "getCurrentStateName") } end })
-- T9b a door, with the zombies' cognition set to 1 ("navigates and uses doors"): closed and unlocked, locked
trial({ tag = "t11_door_closed_cog1", cognition = 1, barrier = true, things = doorWall(false, false), player = { 9, 5 }, zombie = { 3, 5 }, seconds = 60, every = 15, watch = doorWatch })
trial({ tag = "t11_door_locked_cog1", cognition = 1, barrier = true, things = doorWall(false, true), player = { 9, 5 }, zombie = { 3, 5 }, seconds = 120, every = 15, watch = doorWatch })
trial({ tag = "t11_door_closed_cog2", cognition = 2, barrier = true, things = doorWall(false, false), player = { 9, 5 }, zombie = { 3, 5 }, seconds = 40, every = 30, watch = doorWatch })
-- T12 speed round the corner of the corridor of T2, for the other speed options (1 sprinters, 2 fast shamblers)
trial({ tag = "t12_corner_speed1", speed = 1, things = corridor(path), player = { 8, 10 }, zombie = { 1, 2 }, seconds = 40 })
trial({ tag = "t12_corner_speed2", speed = 2, things = corridor(path), player = { 8, 10 }, zombie = { 1, 2 }, seconds = 40 })
-- T10 the target moves: the player walks round a square of 6 squares side while the zombie follows; the path target is logged
trial({ tag = "t10_move_line", things = {}, player = { 10, 2 }, zombie = { 2, 2 }, seconds = 40, after = 5,
    mover = function(k, pl, ox0, oy0)
        if k > 90 then pl:setX(math.min(ox0 + 12.5, pl:getX() + 0.02)) pl:setY(pl:getY() + 0.02) end
    end, watch = pfTarget })
trial({ tag = "t10_move_still", things = {}, player = { 10, 2 }, zombie = { 2, 2 }, seconds = 25, after = 5, watch = pfTarget })
Pz.done()
