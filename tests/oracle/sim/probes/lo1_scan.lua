-- lo1: what containers does the bot's loaded world hold, and what is in them
local ctx = ...
local p = ctx.player()
local cell = getCell()
local px, py = math.floor(p:getX()), math.floor(p:getY())
ctx.emit({kind="pos", x=px, y=py, z=p:getZ()})
local counts, nroom, nobj = {}, 0, 0
local R = 70
local shown = 0
for x = px - R, px + R do
  for y = py - R, py + R do
    local sq = cell:getGridSquare(x, y, 0)
    if sq then
      nobj = nobj + 1
      local objs = sq:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        local n = o:getContainerCount()
        for c = 0, n - 1 do
          local cont = o:getContainerByIndex(c)
          local room = sq:getRoom()
          local rn = room and room:getName() or "none"
          local key = rn .. "|" .. tostring(cont:getType())
          counts[key] = (counts[key] or 0) + 1
          if shown < 15 then
            shown = shown + 1
            ctx.emit({kind="c", x=x, y=y, room=rn, type=cont:getType(), n=cont:getItems():size(), sprite=o:getSprite() and o:getSprite():getName() or "?", obj=tostring(o:getObjectName())})
          end
        end
      end
    end
  end
end
ctx.emit({kind="squares", n=nobj})
local keys = {}
for k in pairs(counts) do keys[#keys+1] = k end
table.sort(keys)
for _, k in ipairs(keys) do ctx.emit({kind="count", key=k, n=counts[k]}) end
