local ctx = ...
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = tostring(v)})
  return v
end
-- shipped shared Lua sees the overridden rolls
local orig = ZombRand
local origF = ZombRandFloat
try("forage coord normal", function() local x, y = forageSystem.getRandomCoord(0, 100, 0, 100) return tostring(x) .. "," .. tostring(y) end)
ZombRand = function(a, b) if b then return a end return 0 end
ZombRandFloat = function(a, b) return a end
try("forage coord overridden", function() local x, y = forageSystem.getRandomCoord(0, 100, 0, 100) return tostring(x) .. "," .. tostring(y) end)
try("forage coord overridden 2", function() local x, y = forageSystem.getRandomCoord(0, 100, 0, 100) return tostring(x) .. "," .. tostring(y) end)
ZombRand = orig; ZombRandFloat = origF
-- Java-side rolls are not reachable: sample one (bandage item roll in a Java call that uses Rand)
local desc = SurvivorFactory.CreateSurvivor()
try("two descs differ", function() local a = SurvivorFactory.CreateSurvivor():getForename() local b = SurvivorFactory.CreateSurvivor():getForename() return a .. " / " .. b end)
-- clock resolution
local t = {}
for i = 1, 5 do t[#t+1] = ctx.ms() end
try("ms x5", function() return table.concat(t, ",") end)
try("getTimestampMs vs getTimestamp", function() return getTimestampMs() .. " " .. getTimestamp() end)
local t0 = ctx.ms()
local c = ItemContainer.new(); c:setCapacity(100)
for i = 1, 20000 do local it = instanceItem("Base.Nails"); c:AddItem(it) end
try("20000 instanceItem+AddItem ms", function() return ctx.ms() - t0 end)
t0 = ctx.ms()
local w = 0
for i = 1, 200 do w = w + c:getCapacityWeight() end
try("200 getCapacityWeight over 20000 items ms", function() return (ctx.ms() - t0) .. " w=" .. w end)
-- perks and xp
local p0 = ctx.player()
local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0)
try("perk level cooking", function() return p:getPerkLevel(Perks.Cooking) end)
try("add xp", function() p:getXp():AddXP(Perks.Cooking, 75) return p:getXp():getXP(Perks.Cooking) .. " level=" .. p:getPerkLevel(Perks.Cooking) end)
try("setPerkLevelDebug", function() p:setPerkLevelDebug(Perks.Strength, 8) return p:getPerkLevel(Perks.Strength) end)
try("LevelPerk", function() p:LevelPerk(Perks.Fitness) return p:getPerkLevel(Perks.Fitness) end)
try("max weight after strength 8 + update", function() p:update() return p:getMaxWeight() end)
try("Perks.Strength", function() return tostring(Perks.Strength) end)
try("moodle types", function() local t = {} for _, n in ipairs({"HUNGRY","THIRST","TIRED","BORED","STRESS","BAD_SMELL"}) do t[#t+1] = n .. "=" .. tostring(MoodleType[n]) end return table.concat(t, " ") end)
try("sleep api", function() return tostring(p.setAsleep) .. " " .. tostring(p.isAsleep) end)
try("is bot player's hunger live", function() return ctx.player():getStats():get(CharacterStat.HUNGER) end)
