-- lo22: fridge factor options, cooking in an oven, battery and fuel drain, clothing wetness, in the running world
local ctx = ...
local bot = ctx.player()
local cell = getCell()
local gt = getGameTime()
local so = getSandboxOptions()
local px, py = math.floor(bot:getX()), math.floor(bot:getY())
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind="try", label=label, ok=ok, v=(type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local function findContainers(wanted)
  local found = {}
  for x = px - 40, px + 40 do for y = py - 40, py + 40 do
    local sq = cell:getGridSquare(x, y, 0)
    if sq then
      local objs = sq:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        for c = 0, o:getContainerCount() - 1 do
          local cont = o:getContainerByIndex(c)
          local t = cont:getType()
          if wanted[t] and not found[t] then found[t] = {cont=cont, obj=o, sq=sq} end
        end
      end
    end
  end end
  return found
end
local function jump(hours)
  local tod = gt:getTimeOfDay() + hours
  while tod >= 24 do tod = tod - 24; gt:setNightsSurvived(gt:getNightsSurvived() + 1) end
  gt:setTimeOfDay(tod)
end
local found = findContainers({fridge=true, freezer=true, stove=true, counter=true})
-- A: fridge factor option
for fv = 1, 6 do
  so:getOptionByName("FridgeFactor"):setValue(fv)
  local its = {}
  for _, t in ipairs({"fridge", "freezer", "counter"}) do
    if found[t] then its[t] = instanceItem("Base.Apple"); found[t].cont:AddItem(its[t]) end
  end
  ctx.tick(5)
  jump(6); ctx.tick(60)
  local row = {}
  for t, it in pairs(its) do row[t] = it:getAge(); found[t].cont:Remove(it) end
  ctx.emit({kind="fridgefactor", option=fv, ages=row})
end
so:getOptionByName("FridgeFactor"):setValue(3)
-- B: cooking in an oven
if found.stove then
  local st = found.stove
  local steak = instanceItem("Base.Steak")
  st.cont:AddItem(steak)
  try("stove methods", function() return tostring(st.obj) .. " type=" .. tostring(st.obj:getObjectName()) end)
  try("activate", function() st.obj:setActivated(true) return tostring(st.obj:Activated()) end)
  try("maxtemp", function() return tostring(st.obj:getMaxTemperature()) .. " cur=" .. tostring(st.obj:getCurrentTemperature()) end)
  try("setmax", function() st.obj:setMaxTemperature(200) return tostring(st.obj:getMaxTemperature()) end)
  try("food cook info", function() return "mintocook=" .. steak:getMinutesToCook() .. " mintoburn=" .. steak:getMinutesToBurn() .. " cookable=" .. tostring(steak:isCookable()) end)
  gt:setMinutesPerDay(8)
  for k = 1, 12 do
    ctx.tick(100)
    ctx.emit({kind="cook", k=k, cur=st.obj:getCurrentTemperature(), act=tostring(st.obj:Activated()), heat=steak:getHeat(), cooking=steak:getCookingTime(), cooked=steak:isCooked(), burnt=steak:isBurnt(), age=steak:getAge(), tod=gt:getTimeOfDay()})
  end
  gt:setMinutesPerDay(90)
  st.obj:setActivated(false)
end
-- C: battery of a torch, equipped and lit
local torch = instanceItem("Base.HandTorch")
try("torch", function() bot:setPrimaryHandItem(torch) torch:setActivated(true) return tostring(torch:isActivated()) .. " uses=" .. torch:getCurrentUsesFloat() .. " delta=" .. torch:getUseDelta() end)
for k = 1, 4 do
  gt:setMinutesPerDay(8)
  ctx.tick(100)
  ctx.emit({kind="torch", k=k, uses=torch:getCurrentUsesFloat(), act=tostring(torch:isActivated()), tod=gt:getTimeOfDay()})
end
gt:setMinutesPerDay(90)
try("torch off", function() torch:setActivated(false) bot:setPrimaryHandItem(nil) return "ok" end)
-- D: generator fuel
local sq
for x = px - 10, px + 10 do for y = py - 10, py + 10 do
  local s = cell:getGridSquare(x, y, 0)
  if s and not sq and s:isFree(false) and s:isOutside() then sq = s end
end end
if sq then
  local gen
  try("generator", function()
    local item = instanceItem("Base.Generator")
    gen = IsoGenerator.new(item, cell, sq)
    gen:setCondition(100); gen:setFuel(50); gen:setActivated(true); gen:setConnected(true)
    return tostring(gen:isActivated()) .. " fuel=" .. gen:getFuel() .. " max=" .. gen:getMaxFuel()
  end)
  if gen then
    for k = 1, 4 do
      gt:setMinutesPerDay(8)
      ctx.tick(100)
      ctx.emit({kind="gen", k=k, fuel=gen:getFuel(), act=tostring(gen:isActivated()), cond=gen:getCondition(), tod=gt:getTimeOfDay(), nights=gt:getNightsSurvived(), power=gen:getTotalPowerUsing()})
    end
    gt:setMinutesPerDay(90)
    try("gen remove", function() gen:setActivated(false) sq:transmitRemoveItemFromSquare(gen) sq:RemoveTileObject(gen) return "ok" end)
  end
end
-- E: clothing wetness and dirt over time, worn by the bot
local shirt = instanceItem("Base.Tshirt_DefaultTEXTURE_TINT")
try("wear", function() bot:setWornItem(shirt:getBodyLocation(), shirt) shirt:setWetness(100) return "wet=" .. shirt:getWetness() .. " dirt=" .. tostring(shirt.getDirtyness and shirt:getDirtyness() or "?") end)
for k = 1, 4 do
  gt:setMinutesPerDay(8)
  ctx.tick(100)
  ctx.emit({kind="shirt", k=k, wet=shirt:getWetness(), tod=gt:getTimeOfDay()})
end
gt:setMinutesPerDay(90)
