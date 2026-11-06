-- S1: place a few objects and items near the bot, then let the server save on quit. Output: JSON lines describing what was placed.
local ctx = ...
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
ctx.emit({tag = "bot", x = bx, y = by, z = p:getZ()})
local function sq(dx, dy) return cell:getGridSquare(bx + dx, by + dy, 0) end
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return ok and v or nil end

-- world items
local s = sq(3, 3)
try("world item axe", function() local w = s:AddWorldInventoryItem("Base.Axe", 0.25, 0.5, 0) return tostring(w) end)
try("world item bandage", function() local w = s:AddWorldInventoryItem("Base.Bandage", 0.75, 0.25, 0) return tostring(w) end)

-- wall-like thumpable
local t
try("thumpable", function()
  local s2 = sq(4, 3)
  t = IsoThumpable.new(cell, s2, "walls_exterior_wooden_01_40", false, {})
  s2:AddSpecialObject(t)
  return tostring(t)
end)

-- container object with items
try("container obj", function()
  local s3 = sq(5, 3)
  local o = IsoObject.new(cell, s3, "furniture_storage_01_16")
  local c = ItemContainer.new("crate", s3, o)
  o:setContainer(c)
  s3:AddSpecialObject(o)
  local it = c:AddItem("Base.Axe")
  c:AddItem("Base.Bandage")
  c:AddItem("Base.TinnedBeans")
  return tostring(o) .. " items=" .. c:getItems():size()
end)

-- door
try("door", function()
  local s4 = sq(6, 3)
  local d = IsoDoor.new(cell, s4, "fixtures_doors_01_0", false)
  s4:AddSpecialObject(d)
  return tostring(d)
end)

try("generator", function()
  local s5 = sq(7, 3)
  local item = instanceItem("Base.Generator")
  local g = IsoGenerator.new(item, cell, s5)
  return tostring(g)
end)

ctx.tick(100)
ctx.emit({tag = "done"})
