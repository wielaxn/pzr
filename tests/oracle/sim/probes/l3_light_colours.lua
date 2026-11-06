-- L3: the climate's named colours and what they are made of, at midnight, dawn and noon of the 14th of each month (clock set, manager updated twice).
local ctx = ...
local gt = getGameTime()
local cm = getClimateManager()
local function colour(ci)
  if ci == nil then return nil end
  local out = {}
  for _, which in ipairs({"getExterior", "getInterior"}) do
    local ok, c = pcall(function() return ci[which](ci) end)
    if ok and c then out[#out + 1] = {c:getR(), c:getG(), c:getB()} else out[#out + 1] = {-1, -1, -1} end
  end
  return out
end
local getters = {"getColNight", "getColNightMoon", "getColNightNoMoon", "getColFog", "getColFogLegacy", "getColFogNew", "getColorNewFog", "getGlobalLight", "getSeasonColor",
  "getFogTintStorm", "getFogTintTropical", "getGlobalLightInternal"}
for month = 0, 11 do
  gt:setMonth(month); gt:setDay(14)
  for _, hour in ipairs({0.0, 5.5, 12.0, 20.0}) do
    gt:setTimeOfDay(hour)
    gt:update(false); cm:update(); gt:update(false); cm:update()
    local row = {tag = "c", mo = month, tod = hour, night = cm:getNightStrength(), amb = cm:getAmbient()}
    for _, g in ipairs(getters) do
      local ok, v = pcall(function() return cm[g](cm) end)
      if ok then
        local c = colour(v)
        row[g] = c or tostring(v)
      else row[g] = "error" end
    end
    local moon = {}
    for _, m in ipairs({"getMoonPhase", "getMoon", "getNightDarkness", "getMoonLight", "getCurrentMoonPhase"}) do
      local ok, v = pcall(function() return cm[m](cm) end)
      if ok then moon[m] = tostring(v) end
    end
    row.moon = moon
    ctx.emit(row)
  end
  ctx.tick(1)
end
ctx.emit({tag = "done"})
