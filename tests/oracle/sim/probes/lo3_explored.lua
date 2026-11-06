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
try("explored", function() return tostring(cont:isExplored()) .. " looted=" .. tostring(cont:isHasBeenLooted()) .. " src=" .. tostring(cont:getSourceGrid()) end)
cont:removeAllItems()
for _, ex in ipairs({false, true}) do
  cont:setExplored(ex)
  for k = 1, 3 do
    try("fill ex="..tostring(ex).." "..k, function()
      ItemPicker.fillContainer(cont, p)
      local s = {} for i=0,cont:getItems():size()-1 do s[#s+1]=cont:getItems():get(i):getFullType() end
      cont:removeAllItems()
      return #s .. ": " .. table.concat(s, ",") .. " explored after=" .. tostring(cont:isExplored())
    end)
  end
end
try("fillContainer nil player", function() ItemPicker.fillContainer(cont, nil) return cont:getItems():size() end)
try("lootdebug obj", function() return tostring(ItemPicker.getLootDebugString(f.obj)) end)
