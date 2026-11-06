-- lo8: sample the container fill for every (room kind present near the bot, container type of that room's distribution)
-- Counters of the room (how often each procedural list was used) are cleared before every fill, so each fill is a first fill.
local ctx = ...
local N = 1000
local p = ctx.player()
local cell = getCell()
local px, py = math.floor(p:getX()), math.floor(p:getY())
local S = Distributions[1]
local function sqInfo(sq)
  local sprites = {}
  local objs = sq:getObjects()
  for i = 0, objs:size() - 1 do
    local sp = objs:get(i):getSprite()
    if sp and sp:getName() then sprites[#sprites + 1] = sp:getName() end
  end
  local zones = {}
  pcall(function()
    local zs = getZones(sq:getX(), sq:getY(), 0)
    for i = 0, zs:size() - 1 do zones[#zones + 1] = tostring(zs:get(i).type) .. ":" .. tostring(zs:get(i).name) end
  end)
  local brooms = {}
  pcall(function()
    local b = sq:getBuilding()
    if b then
      local rs = b:getDef():getRooms()
      for i = 0, rs:size() - 1 do brooms[#brooms + 1] = rs:get(i):getName() end
    end
  end)
  return sprites, zones, brooms
end
-- representative square per room kind, and one without a room
local reps, nonroom = {}, nil
for z = 0, 1 do
for x = px - 40, px + 40 do for y = py - 40, py + 40 do
  local sq = cell:getGridSquare(x, y, z)
  if sq then
    local r = sq:getRoom()
    if r then
      local n = r:getName()
      if not reps[n] then reps[n] = sq end
    elseif z == 0 and not nonroom and sq:isOutside() then nonroom = sq end
  end
end end end
local kinds = {}
for n in pairs(reps) do kinds[#kinds + 1] = n end
table.sort(kinds)
ctx.emit({kind="kinds", kinds=kinds, px=px, py=py})
local extra = {"crate", "shelves", "dresser", "counter", "wardrobe", "bin", "fridge", "desk", "sidetable", "metal_shelves", "cardboardbox", "locker", "filingcabinet", "smallbox"}
local function run(roomName, sq, contType)
  local rd = sq:getRoom() and sq:getRoom():getRoomDef()
  local c = ItemContainer.new(contType, sq, nil)
  c:setSourceGrid(sq)
  local tally, hist = {}, {}
  local t0 = ctx.ms()
  for k = 1, N do
    if rd then rd:getProceduralSpawnedContainer():clear() end
    ItemPicker.fillContainer(c, p)
    local items = c:getItems()
    local n = items:size()
    hist[tostring(n)] = (hist[tostring(n)] or 0) + 1
    for i = 0, n - 1 do local t = items:get(i):getFullType(); tally[t] = (tally[t] or 0) + 1 end
    c:removeAllItems()
  end
  local sprites, zones, brooms = sqInfo(sq)
  ctx.emit({kind="pair", room=roomName, cont=contType, n=N, tally=tally, hist=hist, cap=c:getCapacity(), sprites=sprites, zones=zones, brooms=brooms, x=sq:getX(), y=sq:getY(), z=sq:getZ()})
  ctx.tick(1)
end
for _, rn in ipairs(kinds) do
  local seen = {}
  local conts = {}
  local rv = S[rn]
  if type(rv) == "table" then
    for c, cv in pairs(rv) do if type(cv) == "table" and (cv.procedural or cv.rolls) and c ~= "all" and c ~= "other" then conts[#conts + 1] = c; seen[c] = true end end
  end
  for _, c in ipairs(extra) do if not seen[c] then conts[#conts + 1] = c end end
  table.sort(conts)
  for _, c in ipairs(conts) do run(rn, reps[rn], c) end
end
if nonroom then
  local conts = {}
  for c, cv in pairs(S["all"]) do
    if type(cv) == "table" and (cv.procedural or cv.rolls) and not string.find(c, "^Outfit_") then conts[#conts + 1] = c end
  end
  table.sort(conts)
  for _, c in ipairs(conts) do run("none", nonroom, c) end
end
ctx.emit({kind="done"})
