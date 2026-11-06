-- Thump probe (written for this project): damage a zombie does to a door, a window and a wooden wall in one hit, by number of
-- zombies thumping the same target. Builds the objects on a clear outdoor block near the bot and calls the object's own hit
-- function the way the server does when a zombie's owner reports a hit. One JSON line per hit.
local cell = getCell()
local bot = getOnlinePlayers():get(0)
local bx, by = math.floor(bot:getX()), math.floor(bot:getY())
local function sq(x, y) return cell:getGridSquare(x, y, 0) end
local function clear(ox, oy, n)
    for x = ox, ox + n - 1 do for y = oy, oy + n - 1 do
        local s = sq(x, y)
        if not s or not s:isFree(false) or s:getObjects():size() > 1 or s:getRoom() ~= nil or not s:isOutside() or s:HasTree() then return false end
    end end
    return true
end
local ox, oy
for r = 0, 60, 2 do
    for dx = -r, r, 2 do for dy = -r, r, 2 do
        if not ox and (math.abs(dx) == r or math.abs(dy) == r) and clear(bx + dx, by + dy, 12) then ox, oy = bx + dx, by + dy end
    end end
    if ox then break end
end
if not ox then emit('{"kind":"noarena"}') return end
emit(string.format('{"kind":"arena","ox":%d,"oy":%d}', ox, oy))
local function spawn(n, x, y)
    local zs = {}
    for i = 1, n do
        local list = addZombiesInOutfit(ox + x, oy + y, 0, 1, "Generic01", 0, false, false, false, false, false, false, 1.0)
        local z = list and list:get(0)
        if z then z:setX(ox + x + 0.5) z:setY(oy + y + 0.5) zs[#zs + 1] = z end
    end
    return zs
end
local function report(kind, obj, z, n, hit, before)
    local h = obj.getHealth and obj:getHealth() or -1
    local st = -1
    pcall(function() st = z:getSurroundingThumpers() end)
    emit(string.format('{"kind":"hit","target":"%s","zombies":%d,"hit":%d,"before":%.2f,"after":%.2f,"surround":%d}', kind, n, hit, before, h, st))
end
local function trial(kind, make, n)
    local zs = spawn(n, 5, 6)
    local obj = make()
    if not obj then emit('{"kind":"noobj","target":"' .. kind .. '"}') return end
    for _, z in ipairs(zs) do pcall(function() z:setThumpTarget(obj) end) end
    for hit = 1, 4 do
        local before = obj.getHealth and obj:getHealth() or -1
        pcall(function() obj:Thump(zs[1]) end)
        report(kind, obj, zs[1], n, hit, before)
    end
    for _, z in ipairs(zs) do pcall(function() z:removeFromWorld() z:removeFromSquare() end) end
    pcall(function() obj:getSquare():transmitRemoveItemFromSquare(obj) obj:getSquare():RemoveTileObject(obj) end)
end
local function door() local s = sq(ox + 5, oy + 5) local d = IsoDoor.new(cell, s, getSprite("fixtures_doors_01_1"), true) s:AddSpecialObject(d) s:RecalcAllWithNeighbours(true) return d end
local function window() local s = sq(ox + 5, oy + 5) local w = IsoWindow.new(cell, s, getSprite("fixtures_windows_01_1"), true) s:AddSpecialObject(w) s:RecalcAllWithNeighbours(true) return w end
local function wall() local s = sq(ox + 5, oy + 5) local w = IsoThumpable.new(cell, s, "walls_exterior_wooden_01_25", true, {}) w:setMaxHealth(300) w:setHealth(300) w:setIsThumpable(true) s:AddSpecialObject(w) s:RecalcAllWithNeighbours(true) return w end
for n = 1, 3 do
    trial("door", door, n)
    trial("window", window, n)
    trial("woodwall", wall, n)
end
emit('{"kind":"thump_end"}')
