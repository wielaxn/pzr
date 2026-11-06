local emit = ...
local function try(label, fn)
  local ok, v = pcall(fn)
  emit(label .. " => " .. tostring(ok) .. " " .. tostring(v))
  return ok, v
end
local gt = getGameTime()
local desc = SurvivorFactory.CreateSurvivor()
local p = IsoPlayer.new(getCell(), desc, 10650, 9410, 0)
local st = p:getStats()
local S = CharacterStat
try("CharacterStat.HUNGER", function() return tostring(S.HUNGER) end)
try("get hunger", function() return st:get(CharacterStat.HUNGER) end)
try("all stats", function() local t = {} for _, s in ipairs({"HUNGER","THIRST","FATIGUE","BOREDOM","STRESS","ENDURANCE","TEMPERATURE","MORALE","SANITY","WETNESS","DISCOMFORT","IDLENESS","PAIN","UNHAPPINESS"}) do t[#t+1] = s .. "=" .. tostring(st:get(CharacterStat[s])) end return table.concat(t, " ") end)
try("multiplier", function() return gt:getMultiplier() .. " " .. gt:getThirtyFPSMultiplier() .. " " .. gt:getTimeDelta() .. " " .. gt:getTrueMultiplier() end)
local function snap(tag)
  emit(tag .. " H=" .. st:get(CharacterStat.HUNGER) .. " T=" .. st:get(CharacterStat.THIRST) .. " F=" .. st:get(CharacterStat.FATIGUE) .. " B=" .. st:get(CharacterStat.BOREDOM) .. " E=" .. st:get(CharacterStat.ENDURANCE) .. " tod=" .. gt:getTimeOfDay() .. " age=" .. gt:getWorldAgeHours())
end
snap("start")
for i = 1, 20 do p:update() end
snap("after 20 p:update")
for i = 1, 20 do p:getBodyDamage():Update() end
snap("after 20 bd:Update")
for i = 1, 20 do gt:update(false) end
snap("after 20 gt:update")
for i = 1, 20 do gt:update(false); p:update(); p:getBodyDamage():Update() end
snap("after 20 all three")
try("is local", function() return tostring(p:isLocalPlayer()) end)
try("isAlive", function() return tostring(p:isAlive()) end)
try("player index", function() return tostring(p:getPlayerNum()) end)
try("p:getNutrition", function() local n = p:getNutrition() return n:getWeight() .. " " .. n:getCalories() end)
try("bd methods", function() local bd = p:getBodyDamage() return bd:getHealth() .. " " .. bd:getOverallBodyHealth() end)
try("body temp", function() return p:getBodyDamage():getTemperature() end)
try("thermo", function() return tostring(p:getBodyDamage():getThermoregulator()) end)
