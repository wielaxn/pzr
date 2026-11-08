-- Door damage by thumper strength (fight measurements, item 4). Written for this project; needs the server in debug mode (private fields readable).
-- Zombies are made with the strength option random (strengths 1 to 4) and with the option at Superhuman (5); each zombie's strength is read back. For every
-- target (door, gate, window, wooden wall piece, door with a four-plank barricade, window with a four-plank barricade, door with a metal sheet) and for every
-- strength 1 to 5 and every number of thumpers 1 to 3, the target is made fresh, the chosen zombies are set to thump it and its own hit function is called once
-- per reported thump, six times. One JSON line per hit: the target, the strength, the number of thumpers, the health before and after (and the door's health
-- behind a barricade). The sizes of the strength classes found are emitted first.
local emit = ...
local cell = getCell()
local bot = getOnlinePlayers():get(0)
local bx, by = math.floor(bot:getX()), math.floor(bot:getY())
local HITS = 6    -- the wall run (golden thump_wall) used 24 with option 2 and the targets door and wall300
-- the Strength option at the moment of each thump: the zombies are made first, the option is then set to each value in turn (the first run of this probe left it at 2)
local OPTIONS_AT_HIT = { 1, 2, 3, 4 }   -- golden runs: thump_strength (option 2 only, all targets), thump_strength_opt (1 to 4, five targets)
local TARGET_NAMES = nil   -- nil: all targets; a set {door=true,...} restricts the run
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

local function fieldOf(obj, name)
    local n = getNumClassFields(obj)
    for i = 0, n - 1 do
        local f = getClassField(obj, i)
        if f and tostring(f):find("%." .. name .. "$") then return getClassFieldVal(obj, f) end
    end
end
local function strengthOf(z)
    local ok, v = pcall(fieldOf, z, "strength")
    if ok and v ~= nil then return tonumber(tostring(v)) end
    return nil
end

local so = getSandboxOptions()
local function setStrengthOption(v) so:getOptionByName("ZombieLore.Strength"):setValue(v) end
local function spawn(count, x, y)
    local out = {}
    for _ = 1, count do
        local list = addZombiesInOutfit(ox + x, oy + y, 0, 1, "Generic01", 0, false, false, false, false, false, false, 1.0)
        local z = list and list:get(0)
        if z then z:setX(ox + x + 0.5) z:setY(oy + y + 0.5) out[#out + 1] = z end
    end
    return out
end

-- zombies by strength
local byStrength = { {}, {}, {}, {}, {} }
local all = {}
setStrengthOption(4)
for _, z in ipairs(spawn(70, 10, 10)) do all[#all + 1] = z end
setStrengthOption(1)
for _, z in ipairs(spawn(4, 10, 10)) do all[#all + 1] = z end
setStrengthOption(2)
for _, z in ipairs(spawn(4, 10, 10)) do all[#all + 1] = z end
for _, z in ipairs(all) do
    local s = strengthOf(z)
    if s and byStrength[s] then table.insert(byStrength[s], z) end
end
emit(string.format('{"kind":"classes","n1":%d,"n2":%d,"n3":%d,"n4":%d,"n5":%d}', #byStrength[1], #byStrength[2], #byStrength[3], #byStrength[4], #byStrength[5]))

-- the sprite of a gate: the first door sprite that is made with health 100
local gateSprite
do
    local s = sq(ox + 8, oy + 8)
    for _, prefix in ipairs({ "fixtures_doors_fences_01_", "fixtures_doors_01_", "fencing_01_", "fixtures_doors_garage_01_" }) do
        for i = 0, 79 do
            if not gateSprite then
                local name = prefix .. i
                local ok, hp = pcall(function()
                    if not getSprite(name) then return -1 end
                    local d = IsoDoor.new(cell, s, getSprite(name), true)
                    return d:getHealth()
                end)
                if ok and hp == 100 then gateSprite = name end
            end
        end
    end
end
emit(string.format('{"kind":"gate_sprite","name":"%s"}', tostring(gateSprite)))

local function health(o) local ok, h = pcall(function() return o:getHealth() end) if ok and h then return h end return -1 end
local function door(sprite, north)
    local s = sq(ox + 5, oy + 5)
    local d = IsoDoor.new(cell, s, getSprite(sprite or "fixtures_doors_01_1"), north ~= false)
    s:AddSpecialObject(d) s:RecalcAllWithNeighbours(true)
    return d
end
local function window()
    local s = sq(ox + 5, oy + 5)
    local w = IsoWindow.new(cell, s, getSprite("fixtures_windows_01_1"), true)
    s:AddSpecialObject(w) s:RecalcAllWithNeighbours(true)
    return w
end
local function wall()
    local s = sq(ox + 5, oy + 5)
    local w = IsoThumpable.new(cell, s, "walls_exterior_wooden_01_25", true, {})
    w:setMaxHealth(300) w:setHealth(300) w:setIsThumpable(true)
    s:AddSpecialObject(w) s:RecalcAllWithNeighbours(true)
    return w
end
local function planks(host)
    local b = IsoBarricade.AddBarricadeToObject(host, true)
    for _ = 1, 4 do b:addPlank(bot, instanceItem("Base.Plank")) end
    return b
end
local function metal(host)
    local b = IsoBarricade.AddBarricadeToObject(host, true)
    b:addMetal(bot, instanceItem("Base.SheetMetal"))
    return b
end

-- each target: how to make it, and which object takes the thump (the host itself or its barricade), and which object is the "behind" one
local TARGETS = {
    { name = "door",             make = function() return door(), nil end },
    { name = "gate",             make = function() if not gateSprite then return nil end return door(gateSprite), nil end },
    { name = "window",           make = function() return window(), nil end },
    { name = "wall300",          make = function() return wall(), nil end },
    { name = "door_planks4",     make = function() local d = door() return planks(d), d end },
    { name = "window_planks4",   make = function() local w = window() return planks(w), w end },
    { name = "door_metal",       make = function() local d = door() return metal(d), d end },
}

local function removeObject(o, host)
    for _, x in ipairs({ o, host }) do
        if x then pcall(function() x:getSquare():transmitRemoveItemFromSquare(x) x:getSquare():RemoveTileObject(x) end) end
    end
    local s = sq(ox + 5, oy + 5)
    s:RecalcAllWithNeighbours(true)
end

local function park(z) z:setX(ox + 10.5) z:setY(oy + 10.5) pcall(function() z:setThumpTarget(nil) end) end
for _, z in ipairs(all) do park(z) end

for _, target in ipairs(TARGETS) do
  if TARGET_NAMES == nil or TARGET_NAMES[target.name] then
   for _, optionAtHit in ipairs(OPTIONS_AT_HIT) do
    setStrengthOption(optionAtHit)
    for strength = 1, 5 do
        for n = 1, 3 do
            local pool = byStrength[strength]
            if #pool >= n then
                local obj, behind = target.make()
                if not obj then emit('{"kind":"noobj","target":"' .. target.name .. '"}') break end
                local chosen = {}
                for i = 1, n do
                    local z = pool[i]
                    z:setX(ox + 5.5) z:setY(oy + 6.5)
                    pcall(function() z:setThumpTarget(obj) end)
                    chosen[#chosen + 1] = z
                end
                local lead = chosen[1]
                for hit = 1, HITS do
                    local before, behindBefore = health(obj), behind and health(behind) or -1
                    local ok, err = pcall(function() obj:Thump(lead) end)
                    local st = -1
                    pcall(function() st = lead:getSurroundingThumpers() end)
                    emit(string.format('{"kind":"hit","target":"%s","strength":%d,"option":%d,"thumpers":%d,"hit":%d,"before":%.3f,"after":%.3f,"behind_before":%.3f,"behind_after":%.3f,"surround":%d,"ok":%s}',
                        target.name, strength, optionAtHit, n, hit, before, health(obj), behindBefore, behind and health(behind) or -1, st, tostring(ok)))
                end
                for _, z in ipairs(chosen) do park(z) end
                removeObject(obj, behind)
            end
        end
    end
   end
  end
end
for _, z in ipairs(all) do pcall(function() z:removeFromWorld() z:removeFromSquare() end) end
emit('{"kind":"thump_end"}')
