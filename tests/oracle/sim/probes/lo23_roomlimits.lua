-- lo23: consecutive first-fills in one room without clearing the room's list counters
local ctx = ...
local p = ctx.player()
local cell = getCell()
local px, py = math.floor(p:getX()), math.floor(p:getY())
local reps = {}
for x = px - 40, px + 40 do for y = py - 40, py + 40 do
  local sq = cell:getGridSquare(x, y, 0)
  if sq and sq:getRoom() then
    local n = sq:getRoom():getName()
    local rd = sq:getRoom():getRoomDef()
    reps[n] = reps[n] or {}
    if #reps[n] < 12 then reps[n][#reps[n] + 1] = sq end
  end
end end
local function counters(rd)
  local s = tostring(rd:getProceduralSpawnedContainer())
  local out = {}
  for name, c in string.gmatch(s, "([%w_]+)=(%d+)") do if tonumber(c) > 0 then out[name] = tonumber(c) end end
  return out
end
for _, pr in ipairs({{"kitchen","counter"},{"bedroom","dresser"},{"livingroom","shelves"},{"bathroom","counter"}}) do
  local sqs = reps[pr[1]]
  if sqs then
    for trial = 1, 3 do
      local sq = sqs[1]
      local rd = sq:getRoom():getRoomDef()
      rd:getProceduralSpawnedContainer():clear()
      local c = ItemContainer.new(pr[2], sq, nil)
      c:setSourceGrid(sq)
      local seq = {}
      for k = 1, 30 do
        c:removeAllItems()
        ItemPicker.fillContainer(c, p)
        local items = {}
        for j = 0, c:getItems():size() - 1 do items[#items + 1] = c:getItems():get(j):getFullType() end
        seq[#seq + 1] = {n=#items, items=items, counters=counters(rd)}
      end
      ctx.emit({kind="seq", room=pr[1], cont=pr[2], trial=trial, seq=seq})
      ctx.tick(1)
    end
  end
end
