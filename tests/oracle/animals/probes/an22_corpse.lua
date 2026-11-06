-- an22: dead animals in the world: the body object, its rot over hours, and what the shipped butchering call hands out (counted, not read).
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({tag = "try", label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
local kinds = {"hen", "cow", "sow", "ewe", "rabdoe", "turkeyhen"}
local list = {}
for i, k in ipairs(kinds) do
  local a = A.add(cell, k, bx + 3 * i, by + 120)
  list[#list + 1] = {k = k, a = a, sq = a:getCurrentSquare()}
end
ctx.tick(5)
for _, e in ipairs(list) do
  local d = e.a:getData()
  e.live = {weight = d:getWeight(), size = d:getSize(), meat = e.a:getMeatRatio(), age = d:getAge(), female = d:isFemale(), x = e.a:getX(), y = e.a:getY()}
  e.a:setHealth(0)
end
ctx.tick(30)
local function bodyOf(e)
  local cx, cy = math.floor(e.live.x), math.floor(e.live.y)
  for dx = -3, 3 do for dy = -3, 3 do
    local sq = cell:getGridSquare(cx + dx, cy + dy, 0)
    if sq then
      local b = nil
      pcall(function() b = sq:getDeadBody() end)
      if b then return b, sq end
    end
  end end
  return nil, nil
end
for _, e in ipairs(list) do
  local b, sq = bodyOf(e)
  e.b = b
  local row = {tag = "body", kind = e.k, live = e.live, hasBody = b ~= nil}
  if b then
    pcall(function() row.isAnimal = b:isAnimal() end)
    pcall(function() row.rot = b:getRotStage() end)
    pcall(function() row.weight = b:getWeight() end)
    pcall(function() row.name = b:getName() end)
    pcall(function() row.fresh = b:isFresh() end)
    pcall(function() row.type = b:getAnimalType() end)
    pcall(function() row.age = b:getAge() end)
  end
  ctx.emit(row)
end
local gt = getGameTime()
local function rots(label)
  local t = {tag = "rot", label = label, rows = {}}
  for i, e in ipairs(list) do
    local b = bodyOf(e)
    local r = {}
    if b then
      pcall(function() r.rot = b:getRotStage() end)
      pcall(function() r.rotTime = b:getRotTime() end)
      pcall(function() r.age = b:getAge() end)
      pcall(function() r.hours = b:getHoursSinceDeath() end)
    else r.gone = true end
    t.rows[i] = r
  end
  ctx.emit(t)
end
rots(0)
for h = 1, 96 do
  A.hours(ctx, 1, 1)
  if h == 1 or h == 6 or h == 12 or h == 24 or h == 48 or h == 72 or h == 96 then rots(h) end
end
-- the shipped butchering call on the bodies
local inv = p:getInventory()
for _, e in ipairs(list) do
  local b = bodyOf(e)
  if b then
    local before = inv:getItems():size()
    local ok, err = pcall(function() ButcheringUtil.butcherAnimalFromGround(b, p, false) end)
    local items = {}
    local n = inv:getItems():size()
    for i = before, n - 1 do local it = inv:getItems():get(i) items[#items + 1] = it:getFullType() end
    ctx.emit({tag = "butcher", kind = e.k, ok = ok, err = (not ok) and tostring(err) or nil, got = items, live = e.live})
  end
end
ctx.emit({tag = "done"})
