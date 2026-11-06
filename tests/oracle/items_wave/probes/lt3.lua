-- lt3: loot follow-up: rural factor by region, capacity with several calls, condition edge cases, bag roll counts under options, multi-container objects at chunk load.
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
ctx.emit({kind="rooms", list=roomList, px=px, py=py})
local anyRoom = rooms.bedroom and rooms.bedroom[1] or rooms[roomList[1]][1]
local function plain(rolls, flat, junk)
  return {rolls=rolls, items=flat, junk={rolls=1, items=junk or {}}}
end
local pending = {}   -- cont -> {all=dist or nil, room=dist}
local function install()
  for cont, d in pairs(pending) do
    for _, rn in ipairs(roomList) do D[rn] = D[rn] or {}; D[rn][cont] = d.room or d.all end
    D.all = D.all or {}
    D.all[cont] = d.all or d.room
  end
  ItemPicker.Parse()
end
local function fill(sq, cont, cap)
  local c = ItemContainer.new(cont, sq, nil)
  c:setSourceGrid(sq)
  if cap then c:setCapacity(cap) end
  local rd = sq:getRoom() and sq:getRoom():getRoomDef() or nil
  if rd then rd:getProceduralSpawnedContainer():clear() end
  ItemPicker.fillContainer(c, bot)
  local items, list = c:getItems(), {}
  for i = 0, items:size() - 1 do list[#list + 1] = items:get(i):getFullType() end
  return list
end
local function sampleN(sq, cont, n, cap)
  local t = {}
  for k = 1, n do local key = table.concat(fill(sq, cont, cap), ","); t[key] = (t[key] or 0) + 1 end
  return t
end
-- definitions
pending.pzrrural = {room=plain(1, {"Base.Pen", 50})}
pending.pzrjunkcap = {room=plain(1, {"Base.Pen", 1000, "Base.Pencil", 1000}, {"Base.Axe", 1000})}
pending.pzrallcap = {all=plain(1, {"Base.Axe", 1000}), room=plain(1, {"Base.Pen", 1000, "Base.Pencil", 1000})}
pending.pzrjunkcap2 = {room=plain(1, {"Base.Axe", 1000, "Base.Pen", 1000}, {"Base.Pencil", 1000})}
PL.PzrNA = {rolls=1, items={"Base.Pen", 1000}, junk={rolls=1, items={}}}
PL.PzrNC = {rolls=1, items={"Base.Pencil", 1000}, junk={rolls=1, items={}}}
PL.PzrFB = {rolls=1, items={"Base.Eraser", 1000}, junk={rolls=1, items={}}}
PL.PzrFD = {rolls=1, items={"Base.Bandage", 1000}, junk={rolls=1, items={}}}
local TILE1 = "location_shop_accessories_01_0"
pending.pzrtile0 = {room={procedural=true, procList={{name="PzrNA", min=0, max=99, weightChance=1}, {name="PzrFB", min=0, max=0, weightChance=1, forceForTiles=TILE1}, {name="PzrNC", min=0, max=99, weightChance=1}}}}
pending.pzrroom0 = {room={procedural=true, procList={{name="PzrNA", min=0, max=99, weightChance=1}, {name="PzrFB", min=0, max=0, weightChance=1, forceForRooms="__HAVE__"}, {name="PzrNC", min=0, max=99, weightChance=1}}}}
pending.pzrzoneN = {room={procedural=true, procList={{name="PzrNA", min=0, max=99, weightChance=1}, {name="PzrFB", min=0, max=0, weightChance=1, forceForZones="PzrZoneT"}, {name="PzrNC", min=0, max=99, weightChance=1}}}, all={procedural=true, procList={{name="PzrNA", min=0, max=99, weightChance=1}, {name="PzrFB", min=0, max=0, weightChance=1, forceForZones="PzrZoneT"}, {name="PzrNC", min=0, max=99, weightChance=1}}}}
pending.pzrzoneM = {room={procedural=true, procList={{name="PzrNA", min=0, max=99, weightChance=1}, {name="PzrFB", min=0, max=99, weightChance=1, forceForZones="PzrZoneT"}, {name="PzrFD", min=0, max=99, weightChance=1, forceForTiles=TILE1}, {name="PzrNC", min=0, max=99, weightChance=1}}}}
pending.pzrdueforced = {room={procedural=true, procList={{name="PzrFD", min=1, max=99, weightChance=1}, {name="PzrFB", min=1, max=99, weightChance=1}, {name="PzrNA", min=0, max=99, weightChance=1}}}}
pending.pzrduedue = {room={procedural=true, procList={{name="PzrFD", min=1, max=99, weightChance=3}, {name="PzrFB", min=1, max=99, weightChance=1}, {name="PzrNA", min=0, max=99, weightChance=1}}}}
-- bags to count rolls of
local BAGS = {"Bag_AmmoBox", "Bag_BurglarBag", "Bag_BaseballBag", "Bag_AmmoBox_ShotgunShells", "Bag_BreakdownBag", "Bag_DoctorBag", "Bag_Schoolbag", "Bag_ALICEpack"}
for i, b in ipairs(BAGS) do pending["pzrbag" .. i] = {room=plain(1, {"Base." .. b, 1000})} end
do
  local b = anyRoom:getBuilding()
  local have = "kitchen"
  if b then local rs = b:getDef():getRooms(); for i = 0, rs:size() - 1 do if rs:get(i):getName() ~= anyRoom:getRoom():getName() then have = rs:get(i):getName(); break end end end
  pending.pzrroom0.room.procList[2].forceForRooms = have
end
section("install", install)

-- ------------------------------------------------------------------ rural
section("rural", function()
  local regionSquares = {General={{4000,3000},{4700,3000},{5400,4400}}, Riverside={{4000,5100}}, Rosewood={{7500,11400}}, WestPoint={{9600,6500}}, Muldraugh={{9600,8600}},
                         MarchRidge={{9600,12100}}, Louisville={{11700,3000}}, Jefferson={{12400,4400}}, ValleyStation={{13800,5100}}}
  local oldMax = so:getOptionByName("MaximumDiminishedLoot"):getValue()
  local oldDays = so:getOptionByName("DaysUntilMaximumDiminishedLoot"):getValue()
  local oldRural = so:getOptionByName("RuralLooted"):getValue()
  so:getOptionByName("MaximumDiminishedLoot"):setValue(100)
  so:getOptionByName("DaysUntilMaximumDiminishedLoot"):setValue(1000)
  local wa0 = gt:getWorldAgeHours()
  for _, ageDays in ipairs({0.5, 100, 500, 1000}) do
    setWorldAge(ageDays * 24 + 3)
    for _, rural in ipairs({0, 0.5, 1, 1.5, 2}) do
      so:getOptionByName("RuralLooted"):setValue(rural)
      for region, list in pairs(regionSquares) do
        for _, xy in ipairs(list) do
          local sq = cell:getOrCreateGridSquare(xy[1], xy[2], 0)
          local reg = ItemPicker.getSquareRegion(sq)
          local t = sampleN(sq, "pzrrural", 2500)
          ctx.emit({kind="rural", age_days=ageDays, rural=rural, region=tostring(reg), wanted=region, x=xy[1], y=xy[2], hits=t["Base.Pen"] or 0, n=2500})
        end
      end
    end
  end
  so:getOptionByName("MaximumDiminishedLoot"):setValue(oldMax)
  so:getOptionByName("DaysUntilMaximumDiminishedLoot"):setValue(oldDays)
  so:getOptionByName("RuralLooted"):setValue(oldRural)
  setWorldAge(wa0)
end)

-- ------------------------------------------------------------------ capacity with several calls
section("cap_calls", function()
  for _, cap in ipairs({0.5, 1, 2, 3, 10}) do
    ctx.emit({kind="capcalls", cap=cap, junk_then_main=sampleN(anyRoom, "pzrjunkcap", 4, cap), all_then_room=sampleN(anyRoom, "pzrallcap", 4, cap), main_then_junk2=sampleN(anyRoom, "pzrjunkcap2", 4, cap)})
  end
end)

-- ------------------------------------------------------------------ conditions edge cases
section("cond2", function()
  local sq = anyRoom
  local function addTile(s, sprite) local o = IsoObject.new(cell, s, sprite); s:AddTileObject(o); return o end
  local N = 400
  local function emit(label, room, t) ctx.emit({kind="cond2", label=label, room=room, tally=t}) end
  local rn = sq:getRoom():getName()
  emit("tile_max0_absent", rn, sampleN(sq, "pzrtile0", N))
  local o = addTile(sq, TILE1); emit("tile_max0_present", rn, sampleN(sq, "pzrtile0", N)); sq:RemoveTileObject(o)
  emit("room_max0", rn, sampleN(sq, "pzrroom0", N))
  local mg = getWorld():getMetaGrid()
  local fake = cell:getOrCreateGridSquare(4000, 3000, 0)
  local z = mg:registerZone("PzrZoneN", "PzrZoneT", 3998, 2998, 0, 5, 5)
  emit("zone_max0_noroom_fake", "none", sampleN(fake, "pzrzoneN", N))
  emit("zone_max0_inroom", rn, sampleN(sq, "pzrzoneN", N))
  mg:removeZone(z)
  emit("zone_absent_noroom_fake", "none", sampleN(fake, "pzrzoneN", N))
  local z2 = mg:registerZone("PzrZoneN", "PzrZoneT", sq:getX() - 1, sq:getY() - 1, 0, 3, 3)
  local o2 = addTile(sq, TILE1)
  emit("zone_and_tile_zone_first", rn, sampleN(sq, "pzrzoneM", N))
  sq:RemoveTileObject(o2)
  emit("zone_only_listed_after_nothing", rn, sampleN(sq, "pzrzoneM", N))
  mg:removeZone(z2)
  emit("two_due_forced_together", rn, sampleN(sq, "pzrdueforced", N))
  emit("two_due_weights_3_1", rn, sampleN(sq, "pzrduedue", N))
end)

-- ------------------------------------------------------------------ bag roll counts under options
local function bagRun(label, fills)
  for i, b in ipairs(BAGS) do
    local c = ItemContainer.new("pzrbag" .. i, anyRoom, nil)
    c:setSourceGrid(anyRoom)
    local rd = anyRoom:getRoom():getRoomDef()
    local sizes, tally = {}, {}
    for k = 1, fills do
      rd:getProceduralSpawnedContainer():clear(); c:removeAllItems(); ItemPicker.fillContainer(c, bot)
      local items = c:getItems()
      for j = 0, items:size() - 1 do
        local it = items:get(j)
        if it:IsInventoryContainer() then
          local sub = it:getInventory():getItems()
          sizes[#sizes + 1] = sub:size()
          for q = 0, sub:size() - 1 do local ft = sub:get(q):getFullType(); tally[ft] = (tally[ft] or 0) + 1 end
        end
      end
    end
    ctx.emit({kind="bagrun", label=label, bag=b, sizes=sizes, tally=tally})
  end
end
section("bags_default", function() bagRun("default", 250) end)
section("bags_rolls", function()
  local opt = so:getOptionByName("RollsMultiplier")
  local old = opt:getValue()
  for _, m in ipairs({0.5, 2, 3}) do opt:setValue(m); bagRun("rolls" .. m, 200) end
  opt:setValue(old)
end)
section("bags_zombies", function()
  local names = {}
  for _, n in ipairs({"Zombies", "ZombieConfig.PopulationMultiplier", "ZombiePopLootEffect"}) do
    local o = so:getOptionByName(n)
    names[#names + 1] = n .. "=" .. tostring(o and o:getValue() or "nil")
  end
  ctx.emit({kind="zopts", v=names})
  local z = so:getOptionByName("Zombies"); local pm = so:getOptionByName("ZombieConfig.PopulationMultiplier")
  local oz, op = z:getValue(), pm and pm:getValue()
  z:setValue(3); if pm then pm:setValue(1.0) end
  bagRun("zombies_on", 200)
  z:setValue(oz); if pm then pm:setValue(op) end
end)

-- ------------------------------------------------------------------ chunk-load survey: every object with more than one container, and single fridges and freezers
section("multi", function()
  local rows = {}
  for x = px - 50, px + 50 do for y = py - 50, py + 50 do
    local sq = cell:getGridSquare(x, y, 0)
    if sq then
      local objs = sq:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        local n = o:getContainerCount()
        if n > 0 then
          for ci = 0, n - 1 do
            local cont = o:getContainerByIndex(ci)
            local ty = cont:getType()
            if n > 1 or ty == "freezer" or ty == "fridge" then
              local row = {idx=ci, of=n, type=ty, n=cont:getItems():size(), sprite=o:getSprite() and o:getSprite():getName() or "?", room=sq:getRoom() and sq:getRoom():getName() or ""}
              pcall(function() row.explored = cont:isExplored() end)
              rows[#rows + 1] = row
            end
          end
        end
      end
    end
  end end
  ctx.emit({kind="multi", rows=rows})
end)
ctx.emit({kind="lt3_done"})
