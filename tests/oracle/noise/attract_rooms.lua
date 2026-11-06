-- Sounds around a building: the sound in a room, zombies in the same room, other rooms, outside and on other levels (value read from the sound manager).
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local cell = getCell()
local A = Pz.lib("attract_lib.lua")
local batch, where = A.batch, A.where
Pz.call(p, "setGodMod", true)
-- find the building squares around the spawn
local P0 = { x = 10695.5, y = 9383.5 }
Pz.tpHold(P0.x, P0.y, 0, 90)
Pz.wait(90)
local rooms = {}
for x = math.floor(P0.x) - 40, math.floor(P0.x) + 40 do
    for y = math.floor(P0.y) - 40, math.floor(P0.y) + 40 do
        local sq = cell:getGridSquare(x, y, 0)
        if sq and sq:getRoom() then
            local w = where(sq)
            local key = (w.bx or 0) .. "," .. (w.by or 0)
            rooms[key] = rooms[key] or { n = 0, x = x, y = y, rids = {}, minx = x, maxx = x, miny = y, maxy = y }
            local b = rooms[key]
            b.n = b.n + 1
            b.rids[w.rid or -1] = true
            b.minx, b.maxx, b.miny, b.maxy = math.min(b.minx, x), math.max(b.maxx, x), math.min(b.miny, y), math.max(b.maxy, y)
        end
    end
end
local best, bestKey
for k, b in pairs(rooms) do
    local nr = 0
    for _ in pairs(b.rids) do nr = nr + 1 end
    b.nr = nr
    Pz.log({ ev = "building", key = k, n = b.n, rooms = nr, minx = b.minx, maxx = b.maxx, miny = b.miny, maxy = b.maxy })
    if nr >= 2 and (not best or b.n > best.n) and b.n < 400 then best, bestKey = b, k end
end
if best then
    Pz.log({ ev = "building_chosen", key = bestKey, n = best.n, rooms = best.nr })
    -- sound squares: three inside squares in different rooms (first seen), spots: every square of the box around the building (ground level), upper levels above it
    local soundSq, seen = {}, {}
    for x = best.minx, best.maxx do
        for y = best.miny, best.maxy do
            local sq = cell:getGridSquare(x, y, 0)
            local w = sq and sq:getRoom() and where(sq)
            if w and not seen[w.rid or -1] and #soundSq < 3 then seen[w.rid or -1] = true soundSq[#soundSq + 1] = { x, y } end
        end
    end
    for si, s in ipairs(soundSq) do
        for _, z_level in ipairs({ 0, 1, 2 }) do
            local spots = {}
            for x = best.minx - 8, best.maxx + 8 do
                for y = best.miny - 8, best.maxy + 8 do
                    if (x + y) % 2 == 0 or z_level > 0 then
                        local sq = cell:getGridSquare(x, y, z_level)
                        if sq and sq:isFree(false) and math.sqrt((x - s[1]) ^ 2 + (y - s[2]) ^ 2) <= 16 then spots[#spots + 1] = { x + 0.5, y + 0.5, z_level } end
                    end
                end
            end
            -- batches of 20
            local i = 1
            while i <= #spots do
                local chunk = {}
                for k = i, math.min(i + 19, #spots) do chunk[#chunk + 1] = spots[k] end
                batch("building" .. si .. "_z" .. z_level, 2, s[1], s[2], 0, 30, 30, chunk)
                i = i + 20
                if i > 140 then break end
            end
        end
    end
else
    Pz.log({ ev = "no_building" })
end
if not Pz.suite then Pz.done() end
