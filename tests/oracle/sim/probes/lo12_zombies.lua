local ctx = ...
local p = ctx.player()
local cell = getCell()
local px, py = math.floor(p:getX()), math.floor(p:getY())
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind="try", label=label, ok=ok, v=tostring(v)})
  return ok, v
end
local sq
for x = px - 6, px + 6 do for y = py - 6, py + 6 do
  local s = cell:getGridSquare(x, y, 0)
  if s and s:isFree(false) and not sq then sq = s end
end end
local zz
try("new", function() zz = IsoZombie.new(cell) zz:setX(sq:getX() + 0.5) zz:setY(sq:getY() + 0.5) zz:setZ(0) return tostring(zz:getCurrentSquare()) end)
try("inv", function() return zz:getInventory():getType() .. " n=" .. zz:getInventory():getItems():size() .. " src=" .. tostring(zz:getInventory():getSourceGrid()) end)
try("dress", function() zz:dressInNamedOutfit("Police") return tostring(zz:getOutfitName()) end)
try("inv after dress", function() local inv = zz:getInventory() local s = {} for j=0,inv:getItems():size()-1 do s[#s+1]=inv:getItems():get(j):getFullType() end return #s .. ": " .. table.concat(s, ",") .. " type=" .. inv:getType() end)
try("fill", function()
  local inv = zz:getInventory()
  inv:setSourceGrid(sq)
  ItemPicker.fillContainer(inv, zz)
  local s = {} for j=0,inv:getItems():size()-1 do s[#s+1]=inv:getItems():get(j):getFullType() end
  return #s .. ": " .. table.concat(s, ",")
end)
try("fill player arg", function()
  local inv = zz:getInventory()
  inv:removeAllItems()
  ItemPicker.fillContainer(inv, p)
  local s = {} for j=0,inv:getItems():size()-1 do s[#s+1]=inv:getItems():get(j):getFullType() end
  return #s .. ": " .. table.concat(s, ",")
end)
try("corpse", function()
  local body = IsoDeadBody.new(zz, false)
  return tostring(body) .. " " .. tostring(body:getContainer() and body:getContainer():getType())
end)
