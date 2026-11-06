-- r1: rain filling containers left outside; rain and fire. Rain is forced through the climate manager's admin override.
local ctx = ...
local cell = getCell()
local gt = getGameTime()
local bot = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind = "try", label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local px, py = math.floor(bot:getX()), math.floor(bot:getY())
local outs, ins = {}, nil
for r = 2, 40 do
  for dx = -r, r, 2 do for dy = -r, r, 2 do
    if math.max(math.abs(dx), math.abs(dy)) == r then
      local sq = cell:getGridSquare(px + dx, py + dy, 0)
      if sq and sq:isFree(false) then
        if sq:isOutside() and not sq:isInARoom() and #outs < 40 then outs[#outs + 1] = sq end
        if sq:isInARoom() and not ins then ins = sq end
      end
    end
  end end
end
ctx.emit({kind = "squares", outs = #outs, ins = ins and 1 or 0})
local cm = getClimateManager()
local precip = cm:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY)
local function setrain(v)
  if v <= 0 then precip:setEnableAdmin(false) else precip:setEnableAdmin(true); precip:setAdminValue(v) end
end
local function climate(tag)
  ctx.emit({kind = "climate", tag = tag, raining = cm:isRaining(), rain = cm:getRainIntensity(), precip = cm:getPrecipitationIntensity(), snow = cm:isSnowing(), temp = cm:getTemperature(), tod = gt:getTimeOfDay()})
end
climate("before")
setrain(0.5); ctx.tick(30); climate("admin0.5")
setrain(1.0); ctx.tick(30); climate("admin1.0")
setrain(0.1); ctx.tick(30); climate("admin0.1")
-- floor containers: item type, rain factor from the data, amount after N updates at a forced rain
local types = {"Base.Pot", "Base.Bowl", "Base.Teacup", "Base.BucketLargeWood", "Base.TinCanEmpty", "Base.MugWhite", "Base.EmptyJar", "Base.WaterDish", "Base.WaterBottleEmpty", "Base.PlasticCup"}
local placed = {}
for i, t in ipairs(types) do
  local sq = outs[i]
  if sq then
    local ok, item = pcall(function() return instanceItem(t) end)
    if ok and item then
      local fc = item:getFluidContainer()
      local wi
      pcall(function() wi = sq:AddWorldInventoryItem(item, 0.5, 0.5, 0) end)
      placed[#placed + 1] = {t = t, item = item, fc = fc, sq = sq, wi = wi}
      ctx.emit({kind = "placed", t = t, cap = fc and fc:getCapacity() or -1, raincatcher = fc and fc:getRainCatcher() or -1, wi = tostring(wi), sqoutside = tostring(sq:isOutside())})
    end
  end
end
local function readall(tag, k)
  for _, p in ipairs(placed) do
    ctx.emit({kind = "fill", tag = tag, k = k, t = p.t, amt = p.fc and p.fc:getAmount() or -1, prim = p.fc and tostring(p.fc:getPrimaryFluid()) or "", tainted = p.fc and tostring(p.fc:isTainted()) or ""})
  end
end
readall("dry", 0)
setrain(0.5)
for k = 1, 6 do ctx.tick(100); readall("rain0.5", k * 100) end
try("tod", function() return gt:getTimeOfDay() .. " age=" .. gt:getWorldAgeHours() end)
setrain(0); ctx.tick(50); readall("stopped", 650)
setrain(1.0)
for k = 1, 3 do ctx.tick(100); readall("rain1.0", k * 100) end
setrain(0)
for _, p in ipairs(placed) do pcall(function() p.fc:Empty() end) end
-- rain with the game clock fast: is the rate per update or per game minute?
gt:setMinutesPerDay(8)
setrain(0.5)
for k = 1, 3 do ctx.tick(100); readall("rain0.5_fast", k * 100) end
gt:setMinutesPerDay(90)
setrain(0)
-- an indoor container does not fill
if ins then
  local item = instanceItem("Base.Pot")
  pcall(function() ins:AddWorldInventoryItem(item, 0.5, 0.5, 0) end)
  setrain(1.0); ctx.tick(200)
  ctx.emit({kind = "indoor", amt = item:getFluidContainer():getAmount()})
  setrain(0)
end
