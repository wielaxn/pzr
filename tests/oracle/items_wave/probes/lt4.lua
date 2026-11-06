-- lt4: loot follow-up 2: the rural factor by the zones of a square, the room's "all" list with a full container, bag contents once more.
local D = Distributions[1]
local PL = ProceduralDistributions.list
local function section(name, fn)
  local ok, err = pcall(fn)
  ctx.emit({kind="section", name=name, ok=ok, err=ok and nil or tostring(err)})
end
local rooms, roomList = {}, {}
for x = px - 45, px + 45 do for y = py - 45, py + 45 do
  local sq = cell:getGridSquare(x, y, 0)
  if sq and sq:getRoom() then
    local n = sq:getRoom():getName()
    if not rooms[n] then rooms[n] = {}; roomList[#roomList + 1] = n end
    if #rooms[n] < 4 then rooms[n][#rooms[n] + 1] = sq end
  end
end end
table.sort(roomList)
local anyRoom = rooms.bedroom and rooms.bedroom[1] or rooms[roomList[1]][1]
local function plain(rolls, flat, junk) return {rolls=rolls, items=flat, junk={rolls=1, items=junk or {}}} end
local function zoneSig(x, y)
  local sig = {}
  pcall(function()
    local zs = getZones(x, y, 0)
    for i = 0, zs:size() - 1 do
      local z = zs:get(i)
      local ty, nm = "?", "?"
      pcall(function() ty = tostring(z:getType()) end); pcall(function() nm = tostring(z:getName()) end)
      sig[#sig + 1] = ty .. ":" .. nm
    end
  end)
  table.sort(sig)
  return table.concat(sig, "|")
end
D.all = D.all or {}
D.all.pzrrural = plain(1, {"Base.Pen", 50})
for _, rn in ipairs(roomList) do D[rn] = D[rn] or {}; D[rn].pzrrural = plain(1, {"Base.Pen", 50}); D[rn].pzrcapall = plain(1, {"Base.Pen", 1000, "Base.Pencil", 1000}) end
ItemPicker.Parse()
local function sampleN(sq, cont, n, cap)
  local c = ItemContainer.new(cont, sq, nil)
  c:setSourceGrid(sq)
  if cap then c:setCapacity(cap) end
  local rd = sq:getRoom() and sq:getRoom():getRoomDef() or nil
  local t = {}
  for k = 1, n do
    if rd then rd:getProceduralSpawnedContainer():clear() end
    c:removeAllItems()
    ItemPicker.fillContainer(c, bot)
    local items, list = c:getItems(), {}
    for i = 0, items:size() - 1 do list[#list + 1] = items:get(i):getFullType() end
    local key = table.concat(list, ","); t[key] = (t[key] or 0) + 1
  end
  return t
end
-- rural by zones: fake squares over the map and real outdoor squares around the bot
section("rural2", function()
  local oldMax = so:getOptionByName("MaximumDiminishedLoot"):getValue()
  local oldDays = so:getOptionByName("DaysUntilMaximumDiminishedLoot"):getValue()
  local oldRural = so:getOptionByName("RuralLooted"):getValue()
  so:getOptionByName("MaximumDiminishedLoot"):setValue(100)
  so:getOptionByName("DaysUntilMaximumDiminishedLoot"):setValue(1000)
  local wa0 = gt:getWorldAgeHours()
  setWorldAge(500 * 24 + 3)
  local sigs, picks = {}, {}
  local function consider(sq, label)
    local sig = zoneSig(sq:getX(), sq:getY()) .. "|room=" .. (sq:getRoom() and "y" or "n") .. "|out=" .. tostring(sq:isOutside())
    local region = tostring(ItemPicker.getSquareRegion(sq))
    local key = sig .. "|" .. region
    if not sigs[key] then sigs[key] = true; picks[#picks + 1] = {sq=sq, sig=sig, region=region, label=label} end
  end
  for x = px - 45, px + 45, 3 do for y = py - 45, py + 45, 3 do
    local sq = cell:getGridSquare(x, y, 0)
    if sq and not sq:getRoom() then consider(sq, "real") end
  end end
  for x = 3500, 14500, 250 do for y = 2500, 12900, 250 do
    if #picks < 90 then
      local ok, sq = pcall(function() return cell:getOrCreateGridSquare(x, y, 0) end)
      if ok and sq then consider(sq, "fake") end
    end
  end end
  for _, pk in ipairs(picks) do
    local row = {kind="rural2", label=pk.label, x=pk.sq:getX(), y=pk.sq:getY(), sig=pk.sig, region=pk.region, hits={}}
    for _, rural in ipairs({0, 1, 2}) do
      so:getOptionByName("RuralLooted"):setValue(rural)
      local t = sampleN(pk.sq, "pzrrural", 1500)
      row.hits[tostring(rural)] = t["Base.Pen"] or 0
    end
    ctx.emit(row)
  end
  so:getOptionByName("MaximumDiminishedLoot"):setValue(oldMax)
  so:getOptionByName("DaysUntilMaximumDiminishedLoot"):setValue(oldDays)
  so:getOptionByName("RuralLooted"):setValue(oldRural)
  setWorldAge(wa0)
end)
-- the room's "all" list is a second call
section("all_list", function()
  local rn = anyRoom:getRoom():getName()
  D[rn].all = plain(1, {"Base.Axe", 1000})
  ItemPicker.Parse()
  for _, cap in ipairs({1, 2, 3, 4, 10}) do ctx.emit({kind="alllist", cap=cap, room=rn, tally=sampleN(anyRoom, "pzrcapall", 4, cap)}) end
  D[rn].all = nil
  ItemPicker.Parse()
  ctx.emit({kind="alllist_off", tally=sampleN(anyRoom, "pzrcapall", 4, 10)})
end)
ctx.emit({kind="lt4_done"})
