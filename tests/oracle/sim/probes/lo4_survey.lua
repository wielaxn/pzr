-- lo4: for every container in a room near the bot: its first-load contents, then N refills tallied
local ctx = ...
local N = 60
local p = ctx.player()
local cell = getCell()
local px, py = math.floor(p:getX()), math.floor(p:getY())
local found = {}
for z = 0, 2 do
for x = px - 40, px + 40 do for y = py - 40, py + 40 do
  local sq = cell:getGridSquare(x, y, z)
  if sq then
    local objs = sq:getObjects()
    for i = 0, objs:size()-1 do
      local o = objs:get(i)
      for c = 0, o:getContainerCount()-1 do
        local cont = o:getContainerByIndex(c)
        local room = sq:getRoom()
        found[#found+1] = {cont=cont, room=room and room:getName() or "none", type=cont:getType(), x=x, y=y, z=z, o=o, sq=sq}
      end
    end
  end
end end end
ctx.emit({kind="n", n=#found, px=px, py=py})
local t0 = ctx.ms()
for idx, e in ipairs(found) do
  local cont = e.cont
  local first = {}
  for i=0,cont:getItems():size()-1 do first[#first+1]=cont:getItems():get(i):getFullType() end
  cont:removeAllItems()
  local tally, hist, tot = {}, {}, 0
  for k = 1, N do
    ItemPicker.fillContainer(cont, p)
    local n = cont:getItems():size()
    hist[n] = (hist[n] or 0) + 1
    for i=0,n-1 do local t = cont:getItems():get(i):getFullType(); tally[t]=(tally[t] or 0)+1 end
    cont:removeAllItems()
  end
  local h = {}
  for n, c in pairs(hist) do h[tostring(n)] = c end
  ctx.emit({kind="cont", idx=idx, room=e.room, type=e.type, x=e.x, y=e.y, z=e.z, sprite=e.o:getSprite() and e.o:getSprite():getName() or "?", first=first, fills=N, hist=h, tally=tally})
  if (idx % 10) == 0 then ctx.tick(1) end
end
ctx.emit({kind="done", ms=ctx.ms()-t0})
