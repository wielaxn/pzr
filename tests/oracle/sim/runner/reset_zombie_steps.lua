-- Extra step for the combat cases (written for this project, combat wave): {"op":"zombie_at","as":"z","dx":1.0,"dy":0.0,"face":180,"health":100}
-- makes a fresh zombie object (not added to the world) at the scenario player's position plus (dx, dy), turned to the angle `face` in degrees
-- (the direction its forward vector points, counted from +x toward +y), with the given health. The step needs no reset: the object is dropped with the case.
-- This file is concatenated into the runner after sim_core.lua, so it sees the local table STEPS.
function STEPS.zombie_at(env, s)
    local p = env.named.player
    local z = IsoZombie.new(getCell())
    z:setX(p:getX() + (s.dx or 1.0)) z:setY(p:getY() + (s.dy or 0.0)) z:setZ(p:getZ())
    if s.face ~= nil then
        local a = math.rad(s.face)
        z:setForwardDirection(Vector2.new(math.cos(a), math.sin(a)))
    end
    if s.health ~= nil then z:setHealth(s.health) end
    env.named[s.as or "z"] = z
end

-- {"op":"player_in_room","as":"player","min":10,"max":20,"nth":1,"read":true}: replaces the scenario player by a fresh one standing in the nth (from 1, smallest rooms first)
-- room of the loaded area whose square count is between min and max (rooms with a free square only); with "read" the room's square count is appended to the reads.
local rooms_cache = nil
local function find_rooms(env)
    local cell = getCell()
    local cx, cy = math.floor(env.origin.x), math.floor(env.origin.y)
    local seen, list = {}, {}
    for dx = -45, 45 do
        for dy = -45, 45 do
            local sq = cell:getGridSquare(cx + dx, cy + dy, 0)
            if sq and sq:isInARoom() and sq:isFree(false) then
                local room = sq:getRoom()
                local key = tostring(room)
                if not seen[key] then
                    seen[key] = true
                    list[#list + 1] = { sq = sq, size = room:getSquares():size(), key = key }
                end
            end
        end
    end
    table.sort(list, function(a, b) if a.size ~= b.size then return a.size < b.size end return a.key < b.key end)
    return list
end
function STEPS.player_in_room(env, s)
    rooms_cache = rooms_cache or find_rooms(env)
    local n = 0
    for _, r in ipairs(rooms_cache) do
        if r.size >= (s.min or 0) and r.size <= (s.max or 1e9) then
            n = n + 1
            if n == (s.nth or 1) then
                local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), r.sq:getX() + 0.5, r.sq:getY() + 0.5, 0)
                env.named[s.as or "player"] = p
                env.named.player = p
                env.named.inventory = p:getInventory()
                env.named.stats = p:getStats()
                env.named.xp = p:getXp()
                if s.read then env.reads[#env.reads + 1] = r.size end
                return
            end
        end
    end
    error("no such room")
end
