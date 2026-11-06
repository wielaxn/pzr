local ctx = ...
local p = ctx.player()
local cell = getCell()
local px, py = math.floor(p:getX()), math.floor(p:getY())
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind="try", label=label, ok=ok, v=tostring(v)})
  return ok, v
end
local target
for x = px - 40, px + 40 do for y = py - 40, py + 40 do
  local sq = cell:getGridSquare(x, y, 0)
  if sq and sq:getRoom() and sq:getRoom():getName() == "kitchen" and not target then
    local objs = sq:getObjects()
    for i = 0, objs:size()-1 do
      local o = objs:get(i)
      if o:getContainerCount() > 0 and o:getContainerByIndex(0):getType() == "counter" then target = {sq=sq, cont=o:getContainerByIndex(0)} break end
    end
  end
end end
local rd = target.sq:getRoom():getRoomDef()
try("roomdef", function() return tostring(rd) end)
try("map", function() local m = rd:getProceduralSpawnedContainer() return tostring(m) .. " size=" .. tostring(m:size()) end)
try("keys", function() local m = rd:getProceduralSpawnedContainer() local s = {} local it = m:entrySet():iterator() while it:hasNext() do local e = it:next() s[#s+1]=tostring(e:getKey()) .. "=" .. tostring(e:getValue()) end return table.concat(s, ";") end)
try("fill", function() target.cont:removeAllItems() ItemPicker.fillContainer(target.cont, p) return target.cont:getItems():size() end)
try("keys after", function() local m = rd:getProceduralSpawnedContainer() local s = {} local it = m:entrySet():iterator() while it:hasNext() do local e = it:next() if e:getValue() ~= 0 then s[#s+1]=tostring(e:getKey()) .. "=" .. tostring(e:getValue()) end end return table.concat(s, ";") end)
try("clear", function() rd:getProceduralSpawnedContainer():clear() return rd:getProceduralSpawnedContainer():size() end)
try("rooms keys", function() local n=0 local it = ItemPicker.rooms:keySet():iterator() while it:hasNext() do it:next() n=n+1 end return n end)
try("rooms.kitchen", function() local r = ItemPicker.rooms:get("kitchen") return tostring(r) .. " " .. tostring(r.containers) end)
