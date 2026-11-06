-- Navigation arena probe (written for this project). The driver puts a Lua table `ARENA` in front of this text:
--   ARENA = { size = 14, walls = {{x,y,"N"|"W"}}, blocks = {{x,y}}, doors = {{x,y,"N"|"W",open}}, windows = {{x,y,"N"|"W"}},
--             queries = {{sx,sy,tx,ty,kind}}, ticks = 120, id = "name" }
-- coordinates are relative to a clear outdoor square block of ARENA.size found near the bot. For each query a zombie (kind "zombie")
-- or a script-made player (kind "player") is put at the start square, asked to path to the target square, and the path length the
-- native path finder reports is read together with the number of server updates it took. One JSON line per query.
local cell = getCell()
local bot = getOnlinePlayers():get(0)
local bx, by = math.floor(bot:getX()), math.floor(bot:getY())
local N = ARENA.size or 14
local function sq(x, y) return cell:getGridSquare(x, y, 0) end
local function clearBlock(ox, oy)
    for x = ox - 1, ox + N do for y = oy - 1, oy + N do
        local s = sq(x, y)
        if not s or not s:isFree(false) or s:getObjects():size() > 1 or s:getRoom() ~= nil or not s:isOutside() or s:HasTree() then return false end
    end end
    return true
end
local ox, oy
for r = 0, 60, 2 do
    for dx = -r, r, 2 do for dy = -r, r, 2 do
        if not ox and (math.abs(dx) == r or math.abs(dy) == r) and clearBlock(bx + dx, by + dy) then ox, oy = bx + dx, by + dy end
    end end
    if ox then break end
end
if not ox then emit('{"kind":"noarena"}') return end
emit(string.format('{"kind":"arena","id":"%s","ox":%d,"oy":%d,"size":%d}', ARENA.id or "?", ox, oy, N))
local function at(x, y) return sq(ox + x, oy + y) end
local added = {}
local function track(s, o) added[#added + 1] = { s, o } end
local WALL = { N = "walls_exterior_wooden_01_25", W = "walls_exterior_wooden_01_24" }
local function addWall(x, y, dir)
    local s = at(x, y)
    local w = IsoThumpable.new(cell, s, WALL[dir], dir == "N", {})
    w:setCanBarricade(false)
    s:AddSpecialObject(w)
    track(s, w)
    s:RecalcAllWithNeighbours(true)
end
for _, w in ipairs(ARENA.walls or {}) do addWall(w[1], w[2], w[3]) end
for _, b in ipairs(ARENA.blocks or {}) do
    local s = at(b[1], b[2])
    local w = IsoThumpable.new(cell, s, "walls_exterior_wooden_01_27", false, {})
    w:setBlockAllTheSquare(true) w:setCorner(false)
    s:AddSpecialObject(w) track(s, w) s:RecalcAllWithNeighbours(true)
end
local doorObjs = {}
for i, d in ipairs(ARENA.doors or {}) do
    local s = at(d[1], d[2])
    local door = IsoDoor.new(cell, s, getSprite(d[3] == "N" and "fixtures_doors_01_1" or "fixtures_doors_01_0"), d[3] == "N")
    s:AddSpecialObject(door)
    track(s, door)
    if d[4] then door:ToggleDoorSilent() end
    if d[5] then door:setLocked(true) end
    s:RecalcAllWithNeighbours(true)
    doorObjs[i] = door
end
for _, w in ipairs(ARENA.windows or {}) do
    local s = at(w[1], w[2])
    local win = IsoWindow.new(cell, s, getSprite(w[3] == "N" and "fixtures_windows_01_1" or "fixtures_windows_01_0"), w[3] == "N")
    s:AddSpecialObject(win)
    track(s, win)
    s:RecalcAllWithNeighbours(true)
end
-- let the path finder thread see the new squares
local state = { qi = 0, wait = 0 }
local queries = ARENA.queries or {}
local actor, pf, started
local function newActor(kind, sx, sy)
    if kind == "player" then
        local p = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), ox + sx, oy + sy, 0)
        p:setX(ox + sx + 0.5) p:setY(oy + sy + 0.5) p:setZ(0)
        return p
    end
    local list = addZombiesInOutfit(ox + sx, oy + sy, 0, 1, "Generic01", 0, false, false, false, false, false, false, 1.0)
    local z = list and list:get(0)
    if z then z:setX(ox + sx + 0.5) z:setY(oy + sy + 0.5) z:setZ(0) end
    return z
end
local function finish(res, ticks)
    local len = -1
    pcall(function() len = pf:getPathLength() end)
    local ok, hp = pcall(function() return actor:hasPath() end)
    local nodes = {}
    pcall(function()
        local p = actor:getPath2()
        for i = 0, p:size() - 1 do
            local n = p:getNode(i)
            nodes[#nodes + 1] = string.format("[%.3f,%.3f,%d]", n.x - ox, n.y - oy, n.flags or -1)
        end
    end)
    emit(string.format('{"kind":"query","id":"%s","qi":%d,"sx":%d,"sy":%d,"tx":%d,"ty":%d,"actor":"%s","result":"%s","ticks":%d,"len":%.3f,"haspath":%s,"px":%.2f,"py":%.2f,"nodes":[%s]}',
        ARENA.id or "?", state.qi, queries[state.qi][1], queries[state.qi][2], queries[state.qi][3], queries[state.qi][4], queries[state.qi][5] or "zombie",
        res, ticks, len, tostring(hp), actor:getX() - ox, actor:getY() - oy, table.concat(nodes, ",")))
    if actor.removeFromWorld then pcall(function() actor:removeFromWorld() actor:removeFromSquare() end) end
    actor = nil
end
local handler
handler = function()
    if not actor then
        state.qi = state.qi + 1
        local q = queries[state.qi]
        if not q then
            Events.OnTick.Remove(handler)
            for _, a in ipairs(added) do pcall(function() a[1]:transmitRemoveItemFromSquare(a[2]) a[1]:RecalcAllWithNeighbours(true) end) end
            emit('{"kind":"arena_end"}')
            return
        end
        actor = newActor(q[5] or "zombie", q[1], q[2])
        if not actor then emit('{"kind":"noactor"}') Events.OnTick.Remove(handler) return end
        pf = actor:getPathFindBehavior2()
        pf:reset()
        pf:pathToLocation(ox + q[3], oy + q[4], 0)
        state.ticks = 0
        return
    end
    state.ticks = state.ticks + 1
    local ok, r = pcall(function() return pf:update() end)
    local name = ok and tostring(r) or ("err " .. tostring(r))
    if name ~= "Working" then finish(name, state.ticks) return end
    local has = false
    pcall(function() has = actor:getPath2() ~= nil end)
    if has and state.ticks > 2 then finish("HasPath", state.ticks) return end
    if state.ticks > (ARENA.ticks or 120) then finish("Timeout", state.ticks) end
end
Events.OnTick.Add(handler)
