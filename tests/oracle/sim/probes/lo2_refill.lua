local ctx = ...
local p = ctx.player()
local cell = getCell()
local px, py = math.floor(p:getX()), math.floor(p:getY())
local found = {}
for x = px - 40, px + 40 do for y = py - 40, py + 40 do
  local sq = cell:getGridSquare(x, y, 0)
  if sq and sq:getRoom() then
    local objs = sq:getObjects()
    for i = 0, objs:size()-1 do
      local o = objs:get(i)
      for c = 0, o:getContainerCount()-1 do
        local cont = o:getContainerByIndex(c)
        found[#found+1] = {cont=cont, room=sq:getRoom():getName(), type=cont:getType(), x=x, y=y, obj=o}
      end
    end
  end
end end
ctx.emit({kind="n", n=#found})
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind="try", label=label, ok=ok, v=tostring(v)})
  return ok, v
end
local f = found[1]
for _, e in ipairs(found) do if e.room == "kitchen" and e.type == "counter" then f = e break end end
ctx.emit({kind="target", room=f.room, type=f.type, n=f.cont:getItems():size()})
local cont = f.cont
try("items before", function() local s = {} for i=0,cont:getItems():size()-1 do s[#s+1]=cont:getItems():get(i):getFullType() end return table.concat(s, ",") end)
try("clear", function() cont:removeAllItems() return cont:getItems():size() end)
for k = 1, 5 do
  try("fill"..k, function()
    ItemPicker.fillContainer(cont, p)
    local s = {} for i=0,cont:getItems():size()-1 do s[#s+1]=cont:getItems():get(i):getFullType() end
    cont:removeAllItems()
    return #s .. ": " .. table.concat(s, ",")
  end)
end
try("room/loot info", function() return tostring(ItemPicker.getLootDebugString and ItemPicker.getLootDebugString(cont)) end)
try("getParent", function() return tostring(cont:getParent()) end)
try("hasDistrib", function() return tostring(ItemPicker.hasDistributionForContainerInRoom(cont:getType(), f.room)) end)
try("loot modifier", function() return tostring(ItemPicker.getLootModifier("Food")) end)
try("zombies type", function() return tostring(ItemPicker.getSquareZombiesType and ItemPicker.getSquareZombiesType(cont:getSourceGrid())) end)
