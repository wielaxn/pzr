-- an11: dead animals: the corpse item, its weight and rot over hours; animals as inventory items; butchering inputs.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local gt = getGameTime()
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({tag = "try", label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
local kinds = {"hen", "cockerel", "chick", "cow", "ewe", "sow", "rabdoe", "turkeyhen", "rat", "doe", "lamb", "piglet"}
local list = {}
for i, k in ipairs(kinds) do
  local a = A.add(cell, k, bx + 2 + (i % 8) * 3, by + 20 + math.floor(i / 8) * 3)
  list[#list + 1] = {k = k, a = a}
end
ctx.tick(5)
for _, e in ipairs(list) do
  local d = e.a:getData()
  e.live = {weight = d:getWeight(), size = d:getSize(), meat = e.a:getMeatRatio(), corpseSize = e.a:getCorpseSize(), age = d:getAge(), female = d:isFemale()}
  try("item of " .. e.k, function()
    local it = e.a:becomeCorpseItem()
    e.item = it
    return tostring(it) .. " type=" .. tostring(it and it:getFullType()) .. " weight=" .. tostring(it and it:getActualWeight())
  end)
end
ctx.tick(3)
for _, e in ipairs(list) do
  local it = e.item
  local row = {tag = "item", kind = e.k, live = e.live}
  if it then
    pcall(function() row.type = it:getFullType() end)
    pcall(function() row.weight = it:getActualWeight() end)
    pcall(function() row.name = it:getName() end)
    pcall(function() row.cat = it:getDisplayCategory() end)
    pcall(function() row.mod = it:getModData() end)
  end
  ctx.emit(row)
end
-- kill in the world and look at the body
local victims = {}
for i, k in ipairs({"hen", "cow", "sow"}) do
  local a = A.add(cell, k, bx + 2 + i * 3, by + 26)
  victims[#victims + 1] = {k = k, a = a}
end
ctx.tick(3)
for _, v in ipairs(victims) do
  try("kill " .. v.k, function() v.a:setHealth(0) return v.a:getHealth() end)
end
ctx.tick(20)
for _, v in ipairs(victims) do
  local row = {tag = "body", kind = v.k, alive = v.a:isAlive(), dead = v.a:isDead()}
  pcall(function() local sq = v.a:getCurrentSquare() local b = sq:getDeadBody() row.hasBody = b ~= nil if b then row.rot = b:getRotStage() row.bodyType = tostring(b) row.isAnimal = tostring(b:isAnimal()) end end)
  ctx.emit(row)
end
ctx.emit({tag = "done"})
