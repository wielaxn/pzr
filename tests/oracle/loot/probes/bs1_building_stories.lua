-- bs1: building stories and dead-survivor stories run directly on the buildings around the bot, with the deltas they cause. Needs --sandbox Zombies=3.
-- Our own harness code. Validity of every building story on every building is recorded first (force false), then each story runs on the next valid building.
local function rd(f) local ok, v = pcall(f); if ok then return v end return nil end
ctx.tick(60)
local RADIUS = 80
local seen, defs = {}, {}
for x = px - RADIUS, px + RADIUS do for y = py - RADIUS, py + RADIUS, 1 do
  local sq = cell:getGridSquare(x, y, 0)
  local b = sq and sq:getBuilding()
  if b then
    local d = b:getDef()
    local key = d:getX() .. "," .. d:getY()
    if not seen[key] then seen[key] = true; defs[#defs + 1] = d end
  end
end end
local function scan(d)
  local f = {zombies=0, corpses=0, fires=0, floorItems=0, smashed=0, barricades=0, doorsDestroyed=0, doorsOpen=0, containerItems=0, toiletPaper=0, windowsOpen=0}
  local items = {}
  for z = rd(function() return d:getMinLevel() end) or 0, rd(function() return d:getMaxLevel() end) or 0 do
    for x = d:getX() - 1, d:getX2() + 1 do for y = d:getY() - 1, d:getY2() + 1 do
      local sq = cell:getGridSquare(x, y, z)
      if sq then
        local os = sq:getObjects()
        for i = 0, os:size() - 1 do
          local o = os:get(i)
          if instanceof(o, "IsoDoor") then
            if o:IsOpen() then f.doorsOpen = f.doorsOpen + 1 end
            if rd(function() return o:isDestroyed() end) then f.doorsDestroyed = f.doorsDestroyed + 1 end
          elseif instanceof(o, "IsoWindow") then
            if rd(function() return o:isSmashed() end) then f.smashed = f.smashed + 1 end
            if o:IsOpen() then f.windowsOpen = f.windowsOpen + 1 end
          elseif instanceof(o, "IsoBarricade") then f.barricades = f.barricades + 1 end
          for c = 0, (rd(function() return o:getContainerCount() end) or 0) - 1 do
            local cont = o:getContainerByIndex(c); local its = cont:getItems()
            f.containerItems = f.containerItems + its:size()
            for k = 0, its:size() - 1 do if its:get(k):getType() == "ToiletPaper" then f.toiletPaper = f.toiletPaper + 1 end end
          end
        end
        if sq:haveFire() then f.fires = f.fires + 1 end
        local wo = sq:getWorldObjects(); f.floorItems = f.floorItems + wo:size()
        for k = 0, wo:size() - 1 do local t = wo:get(k):getItem():getFullType(); items[t] = (items[t] or 0) + 1 end
        f.corpses = f.corpses + sq:getStaticMovingObjects():size()
        local mo = sq:getMovingObjects()
        for i = 0, mo:size() - 1 do if instanceof(mo:get(i), "IsoZombie") then f.zombies = f.zombies + 1 end end
      end
    end end
  end
  f.itemTypes = items
  return f
end
local function cleanLiving(d)
  for z = rd(function() return d:getMinLevel() end) or 0, rd(function() return d:getMaxLevel() end) or 0 do
    for x = d:getX() - 1, d:getX2() + 1 do for y = d:getY() - 1, d:getY2() + 1 do
      local sq = cell:getGridSquare(x, y, z)
      if sq then
        local mo = sq:getMovingObjects()
        for i = mo:size() - 1, 0, -1 do local m = mo:get(i); if instanceof(m, "IsoZombie") then pcall(function() m:removeFromWorld(); m:removeFromSquare() end) end end
      end
    end end
  end
end
local function delta(a, b)
  local r = {}
  for k, v in pairs(b) do
    if k ~= "itemTypes" then r[k] = v - a[k] end
  end
  local it = {}
  for t, c in pairs(b.itemTypes) do local dd = c - (a.itemTypes[t] or 0); if dd ~= 0 then it[t] = dd end end
  r.itemTypes = it
  return r
end
local function describe(d)
  local names = {}
  local rl = d:getRooms()
  for i = 0, rl:size() - 1 do names[#names + 1] = rd(function() return rl:get(i):getName() end) end
  return {x=d:getX(), y=d:getY(), rooms=d:getRoomsNumber(), names=names, allExplored=rd(function() return d:isAllExplored() end), rural=rd(function() return d:isRural() end)}
end
local descs = {}
for i, d in ipairs(defs) do descs[i] = describe(d) end
ctx.emit({kind="bs1_buildings", n=#defs, bot={px, py}, b=descs})
local w = getWorld()
local rbs = w:getRandomizedBuildingList()
local rbb = w:getRBBasic()
-- validity matrix
local valid = {}
for i = 0, rbs:size() - 1 do
  local s = rbs:get(i)
  local row = {}
  for j, d in ipairs(defs) do row[j] = rd(function() return s:isValid(d, false) and 1 or 0 end) or -1 end
  valid[#valid + 1] = {name=rd(function() return s:getName() end), v=row}
end
ctx.emit({kind="bs1_valid", rows=valid})
local rdsList = rbb:getSurvivorStories()
local rvalid = {}
for i = 0, rdsList:size() - 1 do
  local s = rdsList:get(i)
  local row = {}
  for j, d in ipairs(defs) do row[j] = rd(function() return s:isValid(d, false) and 1 or 0 end) or -1 end
  rvalid[#rvalid + 1] = {name=rd(function() return s:getName() end), chance=rd(function() return s:getChance() end), minD=rd(function() return s:getMinimumDays() end), maxD=rd(function() return s:getMaximumDays() end), unique=rd(function() return s:isUnique() end), rat=rd(function() return s:isRat() end), v=row}
end
ctx.emit({kind="bs1_rds_list", rows=rvalid})
-- run each building story (reps on valid buildings, force=false validity)
local REPS = 3
for i = 0, rbs:size() - 1 do
  local s = rbs:get(i)
  local name = rd(function() return s:getName() end)
  local ran = 0
  for j, d in ipairs(defs) do
    if ran < REPS and valid[i + 1].v[j] == 1 then
      local a = scan(d)
      local ok, err = pcall(function() s:randomizeBuilding(d) end)
      local b = scan(d)
      ctx.emit({kind="bs1_rb", story=name, b=j, ok=ok, err=(not ok) and tostring(err) or nil, delta=delta(a, b), explored=rd(function() return d:isAllExplored() end), alarmed=rd(function() return d:isAlarmed() end)})
      cleanLiving(d)
      ran = ran + 1
    end
  end
  if ran == 0 then ctx.emit({kind="bs1_rb", story=name, none=true}) end
end
-- run each dead survivor story directly (no validity gate), on the buildings valid for it, 3 reps
for i = 0, rdsList:size() - 1 do
  local s = rdsList:get(i)
  local name = rd(function() return s:getName() end)
  local ran = 0
  for j, d in ipairs(defs) do
    if ran < REPS and rvalid[i + 1].v[j] == 1 then
      local a = scan(d)
      local ok, err = pcall(function() rbb:doRandomDeadSurvivorStory(d, s) end)
      local b = scan(d)
      ctx.emit({kind="bs1_rds", story=name, b=j, ok=ok, err=(not ok) and tostring(err) or nil, delta=delta(a, b)})
      cleanLiving(d)
      ran = ran + 1
    end
  end
  if ran == 0 then ctx.emit({kind="bs1_rds", story=name, none=true}) end
end
ctx.emit({kind="bs1_done"})
