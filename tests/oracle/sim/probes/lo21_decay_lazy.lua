-- lo20: item ageing and decay in the running world (the bot is connected, chunks around it are loaded)
local ctx = ...
local bot = ctx.player()
local cell = getCell()
local gt = getGameTime()
local so = getSandboxOptions()
local px, py = math.floor(bot:getX()), math.floor(bot:getY())
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind="try", label=label, ok=ok, v=tostring(v)})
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
local function age(f) return f:getAge() end
local found = findContainers({fridge=true, freezer=true, counter=true, bin=true, stove=true, microwave=true, dresser=true})
local names = {}
for t in pairs(found) do names[#names + 1] = t end
table.sort(names)
ctx.emit({kind="found", types=names})
-- Section A: ageing in world containers
local foods = {"Base.Steak", "Base.Apple", "Base.Bread", "Base.Cheese"}
local items = {}
for _, t in ipairs(names) do
  items[t] = {}
  for _, fn in ipairs(foods) do
    local it = instanceItem(fn)
    found[t].cont:AddItem(it)
    items[t][fn] = it
  end
end
local floorItems = {}
local fsq = found.counter and found.counter.sq or cell:getGridSquare(px, py, 0)
for _, fn in ipairs(foods) do
  local it = instanceItem(fn)
  floorItems[fn] = it
  pcall(function() fsq:AddWorldInventoryItem(it, 0.5, 0.5, 0) end)
end
local function report(phase)
  for _, t in ipairs(names) do
    local row = {}
    for _, fn in ipairs(foods) do row[fn] = items[t][fn]:getAge() end
    local c = found[t].cont
    ctx.emit({kind="age", phase=phase, cont=t, ages=row, powered=tostring(pcall(function() return c:isPowered() end) and c:isPowered()), temp=tostring(pcall(function() return c:getTemperature() end) and c:getTemperature()), agefac=tostring(pcall(function() return c:getAgeFactor() end) and c:getAgeFactor())})
  end
  local row = {}
  for _, fn in ipairs(foods) do row[fn] = floorItems[fn]:getAge() end
  ctx.emit({kind="age", phase=phase, cont="floor", ages=row})
  local row2 = {}
  for _, fn in ipairs(foods) do row2[fn] = tostring(pcall(function() return floorItems[fn]:getWorldItem() end)) end
end
local function jump(hours)
  local tod = gt:getTimeOfDay() + hours
  local nights = gt:getNightsSurvived()
  while tod >= 24 do tod = tod - 24 end
  gt:setTimeOfDay(tod)
  if hours >= 24 then gt:setNightsSurvived(nights + math.floor(hours / 24)) end
end
ctx.emit({kind="clock", nights=gt:getNightsSurvived(), tod=gt:getTimeOfDay(), age=gt:getWorldAgeHours()})
report("t0")
jump(6); ctx.tick(100); report("+6h_100ticks")
ctx.tick(400); report("+6h_500ticks")
jump(6); ctx.tick(100); report("+12h_100ticks")
jump(24); ctx.tick(100); report("+36h_100ticks")
ctx.tick(600); report("+36h_700ticks")
jump(24); ctx.tick(100); report("+60h_100ticks")
