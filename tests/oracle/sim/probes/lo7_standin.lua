local ctx = ...
local p = ctx.player()
local cell = getCell()
local px, py = math.floor(p:getX()), math.floor(p:getY())
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind="try", label=label, ok=ok, v=tostring(v)})
  return ok, v
end
local roomsq
for x = px - 40, px + 40 do for y = py - 40, py + 40 do
  local sq = cell:getGridSquare(x, y, 0)
  if sq and sq:getRoom() and sq:getRoom():getName() == "bedroom" and not roomsq then roomsq = sq end
end end
local rd = roomsq:getRoom():getRoomDef()
local c
try("new typed", function() c = ItemContainer.new("dresser", roomsq, nil) return tostring(c) end)
if not c then try("new plain", function() c = ItemContainer.new() c:setType("dresser") return tostring(c) end) end
try("setSource", function() c:setSourceGrid(roomsq) return tostring(c:getSourceGrid()) end)
try("cap", function() return c:getCapacity() end)
try("rename", function()
  rd:setName("kitchen")
  local sq2 = roomsq
  return roomsq:getRoom():getName() .. " / " .. rd:getName()
end)
try("fill as kitchen counter", function()
  c:setType("counter")
  local out = {}
  for k = 1, 4 do
    rd:getProceduralSpawnedContainer():clear()
    c:removeAllItems()
    ItemPicker.fillContainer(c, p)
    local s = {} for i=0,c:getItems():size()-1 do s[#s+1]=c:getItems():get(i):getFullType() end
    out[#out+1] = #s .. ": " .. table.concat(s, ",")
  end
  return table.concat(out, " | ")
end)
try("fill unknown room", function()
  rd:setName("zzz_nonexistent")
  c:setType("counter")
  rd:getProceduralSpawnedContainer():clear()
  c:removeAllItems()
  ItemPicker.fillContainer(c, p)
  return c:getItems():size()
end)
try("fill sidetable in garage", function()
  rd:setName("garage")
  c:setType("shelves")
  rd:getProceduralSpawnedContainer():clear()
  c:removeAllItems()
  ItemPicker.fillContainer(c, p)
  local s = {} for i=0,c:getItems():size()-1 do s[#s+1]=c:getItems():get(i):getFullType() end
  return #s .. ": " .. table.concat(s, ",") .. " cap=" .. c:getCapacity()
end)
rd:setName("bedroom")
