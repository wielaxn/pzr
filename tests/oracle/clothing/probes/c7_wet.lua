-- c7: getting wet and drying. A player (outdoors or indoors) wearing some items, a forced rain or air temperature, updates; the clothing
-- wetness of every worn item, the body wetness and the per-part wetness are read after chosen updates.
local _ok, _err = pcall(function()
local cm = getClimateManager()
local function chan(id) return cm:getClimateFloat(id) end
local precip, temperature, wind = chan(ClimateManager.FLOAT_PRECIPITATION_INTENSITY), chan(ClimateManager.FLOAT_TEMPERATURE), chan(ClimateManager.FLOAT_WIND_INTENSITY)
local function force(rain, temp, wnd)
  cm:resetOverrides(); cm:resetAdmin()
  precip:setEnableAdmin(true); precip:setAdminValue(rain)
  temperature:setEnableAdmin(true); temperature:setAdminValue(temp)
  wind:setEnableAdmin(true); wind:setAdminValue(wnd or 0)
  gt:setTimeOfDay(12.0 + ((ctx.ticks() * 7) % 600) / 60.0); gt:update(false); cm:update()
end
local function case(name, fulls, sq, rain, temp, nupd, wet0, reads)
  force(rain, temp)
  local p = newp(0, 0, sq)
  local its = {}
  for i, f in ipairs(fulls) do its[i] = wear(p, f); if wet0 then its[i]:setWetness(wet0) end end
  set_m(4.5)
  local bd = p:getBodyDamage()
  local rows = {}
  for u = 0, nupd do
    if u > 0 then set_m(4.5); p:update() end
    if reads[u] then
      local w = {}
      for i, it in ipairs(its) do w[#w + 1] = string.format("%.5g", it:getWetness()) end
      rows[#rows + 1] = {u = u, items = table.concat(w, ","), body = p:getStats():get(CharacterStat.WETNESS),
        torso = bd:getBodyPart(BodyPartType.Torso_Upper):getWetness(), head = bd:getBodyPart(BodyPartType.Head):getWetness(), foot = bd:getBodyPart(BodyPartType.Foot_L):getWetness(),
        outside = tostring(p:getCurrentSquare() and p:getCurrentSquare():isOutside()), raining = tostring(cm:isRaining()), rainv = cm:getRainIntensity(), tempv = cm:getTemperature()}
    end
  end
  ctx.emit({kind = "wet", name = name, worn = table.concat(fulls, ","), rain = rain, temp = temp, wet0 = wet0 or 0, rows = rows})
end
local R = {[0] = true, [1] = true, [2] = true, [5] = true, [10] = true, [20] = true, [40] = true, [80] = true}
local out, inn = OUT[3], INN[3]
ctx.emit({kind = "sq", out = tostring(out:isOutside()), inn = tostring(inn:isOutside()), outroom = tostring(out:isInARoom()), innroom = tostring(inn:isInARoom())})
for _, rain in ipairs({0.2, 0.5, 1.0}) do
  case("naked", {}, out, rain, 15, 80, nil, R)
  for _, f in ipairs({"Base.Tshirt_Sport", "Base.Dungarees", "Base.Hat_WinterHat", "Base.Jacket_Padded", "Base.Shoes_ArmyBoots", "Base.Apron_Garbage"}) do
    case(f, {f}, out, rain, 15, 80, nil, R)
  end
end
case("naked-indoors", {}, inn, 0.5, 15, 80, nil, R)
case("jacket-indoors", {"Base.Jacket_Padded"}, inn, 0.5, 15, 80, nil, R)
-- drying from 100 outdoors at several air temperatures, and indoors
for _, t in ipairs({-10, 0, 5, 10, 15, 25, 35}) do
  case("dry-jacket", {"Base.Jacket_Padded"}, out, 0, t, 80, 100, R)
  case("dry-tshirt", {"Base.Tshirt_Sport"}, out, 0, t, 80, 100, R)
end
case("dry-jacket-indoors", {"Base.Jacket_Padded"}, inn, 0, 15, 80, 100, R)
case("dry-tshirt-indoors", {"Base.Tshirt_Sport"}, inn, 0, 15, 80, 100, R)
cm:resetOverrides(); cm:resetAdmin()
ctx.emit({kind = "done"})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c7_wet", err = tostring(_err)}) end
