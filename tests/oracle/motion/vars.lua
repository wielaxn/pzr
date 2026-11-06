-- Speed against the speed variables: the same walk, run and sprint segments under different shoes, endurance, load, sprinting skill and injury.
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local CENTRE = M.CENTRE
local TILES = 12
local held = { endurance = nil }

-- keep a statistic at a value for the whole test (the game moves it at every update)
local function holdEndurance(v) held.endurance = v end
Pz.spawn(function()
    while true do
        if held.endurance then
            local stats = p:getStats()
            stats:set(CharacterStat.ENDURANCE, held.endurance)
        end
        Pz.wait(1)
    end
end)

local function segment(label, gait)
    local keys = gait == "walk" and { "w", "d" } or gait == "run" and { "shift", "w", "d" } or { "alt", "w", "d" }
    Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
    Pz.wait(60)
    M.run("var_" .. label .. "_" .. gait, keys, TILES, 700, CENTRE.x, CENTRE.y)
end

local function allGaits(label)
    for _, g in ipairs({ "walk", "run", "sprint" }) do segment(label, g) end
end

allGaits("base")
-- endurance moodle levels: the stat at 0.6, 0.4, 0.2 and 0.05 (levels 1 to 4)
for _, e in ipairs({ 0.6, 0.4, 0.2, 0.05 }) do
    holdEndurance(e)
    allGaits("end" .. string.format("%.2f", e))
end
holdEndurance(nil)
p:getStats():set(CharacterStat.ENDURANCE, 1.0)
-- sprinting skill
for _, lvl in ipairs({ 5, 10 }) do
    p:setPerkLevelDebug(Perks.Sprinting, lvl)
    allGaits("sprintskill" .. lvl)
end
p:setPerkLevelDebug(Perks.Sprinting, 0)
-- no shoes
local shoes = p:getWornItems()
Pz.log({ ev = "worn_count", cnt = shoes:size() })
local worn = {}
for i = 0, shoes:size() - 1 do worn[#worn + 1] = shoes:get(i):getItem() end
for _, it in ipairs(worn) do
    if it:getBodyLocation() == ItemBodyLocation.SHOES then p:removeWornItem(it) end
end
Pz.wait(30)
allGaits("noshoes")
-- heavy load: items until the carried weight is above the limit by 0, 25, 50, 75 percent
local inv = p:getInventory()
local limit = p:getMaxWeight()
Pz.log({ ev = "limit", cnt = limit, carried = inv:getCapacityWeight() })
for _, ratio in ipairs({ 1.1, 1.3, 1.55, 1.8 }) do
    local want = limit * ratio
    while p:getInventory():getCapacityWeight() < want do
        p:getInventory():AddItem("Base.Axe")
    end
    Pz.wait(30)
    Pz.log({ ev = "load", ratio = ratio, carried = p:getInventory():getCapacityWeight() })
    allGaits("load" .. string.format("%.2f", ratio))
end
if not Pz.suite then Pz.done() end
