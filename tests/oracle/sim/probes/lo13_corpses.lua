-- lo13: items in the inventory of a corpse by outfit and sex: N fills of the corpse's container, one corpse per outfit
local ctx = ...
local N = 600
local p = ctx.player()
local cell = getCell()
local px, py = math.floor(p:getX()), math.floor(p:getY())
local sq
for x = px - 6, px + 6 do for y = py - 6, py + 6 do
  local s = cell:getGridSquare(x, y, 0)
  if s and s:isFree(false) and not sq then sq = s end
end end
local outs = {}
for k, v in pairs(Distributions[1]["all"]) do
  if type(v) == "table" and string.find(k, "^Outfit_") then outs[#outs + 1] = string.sub(k, 8) end
end
table.sort(outs)
local extra = {"Generic01", "Generic02", "Generic03", "Generic04", "Generic05", "ZzNoSuchOutfit"}
for _, e in ipairs(extra) do outs[#outs + 1] = e end
local function sample(outfit, female)
  local zz = IsoZombie.new(cell)
  zz:setX(sq:getX() + 0.5); zz:setY(sq:getY() + 0.5); zz:setZ(0)
  zz:setFemale(female)
  pcall(function() zz:dressInNamedOutfit(outfit) end)
  local body = IsoDeadBody.new(zz, false)
  local cont = body:getContainer()
  local ctype = cont:getType()
  local out = tostring(body:getOutfitName())
  local first = {}
  for j = 0, cont:getItems():size() - 1 do first[#first + 1] = cont:getItems():get(j):getFullType() end
  local tally, hist = {}, {}
  for k = 1, N do
    cont:removeAllItems()
    ItemPicker.fillContainer(cont, p)
    local items = cont:getItems()
    hist[tostring(items:size())] = (hist[tostring(items:size())] or 0) + 1
    for j = 0, items:size() - 1 do local t = items:get(j):getFullType(); tally[t] = (tally[t] or 0) + 1 end
  end
  ctx.emit({kind="corpse", outfit=outfit, bodyoutfit=out, female=female, ctype=ctype, n=N, tally=tally, hist=hist, first=first})
  pcall(function() body:removeFromWorld(); body:removeFromSquare() end)
  ctx.tick(1)
end
for i, o in ipairs(outs) do
  sample(o, (i % 2) == 0)
end
sample("Police", true); sample("Police", false)
ctx.emit({kind="done"})
