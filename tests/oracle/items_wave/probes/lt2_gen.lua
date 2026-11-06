-- lt2: loot items-wave probe (generated from lt2_template.lua by gen_lt2.py). Synthetic lists are put into the shipped Lua tables and the Java side re-reads them
-- with ItemPicker.Parse(); a stand-in container made with a kind and a square is filled by ItemPicker.fillContainer.
local D = Distributions[1]
local PL = ProceduralDistributions.list
local ITEMS = {"Base.Pen","Base.Pencil","Base.Eraser","Base.Bandage","Base.Lighter","Base.Matches","Base.Battery","Base.Thread"}
local HASH_SETS = {{k=3,names={"GsbeK","zgsy","bRan"},weights={2,5,3}},{k=4,names={"EMfAdgg","GqpV","qAMFsHl","ioEJ"},weights={3,1,4,2}},{k=5,names={"rnnV","erAC","dclsx","fxiCv","LcbEw"},weights={3,1,4,2,5}},{k=6,names={"cbMOeE","Utui","eCIx","VVTi","wfREeA","FKaN"},weights={2,5,3,1,4,2}},{k=8,names={"zDmbX","pXjYdO","CgOI","eRmmEq","TaWEI","lorX","ISHGNW","zYSof"},weights={1,2,3,4,5,6,7,8}}}
local BAG_TOPS = {"Bag_ALICE_BeltSus","Bag_ALICEpack","Bag_ALICEpack_Army","Bag_ALICEpack_DesertCamo","Bag_AmmoBox","Bag_AmmoBox_308","Bag_AmmoBox_38","Bag_AmmoBox_44","Bag_AmmoBox_45","Bag_AmmoBox_9mm","Bag_AmmoBox_Hunting","Bag_AmmoBox_Mixed","Bag_AmmoBox_ShotgunShells","Bag_BaseballBag","Bag_BigHikingBag","Bag_BigHikingBag_Travel","Bag_BirthdayBasket","Bag_BowlingBallBag","Bag_BreakdownBag","Bag_BurglarBag","Bag_ChestRig","Bag_ConstructionBag","Bag_Dancer","Bag_DeadMice","Bag_DeadRats","Bag_DeadRoaches","Bag_DoctorBag","Bag_DoctorBag_Money","Bag_DuffelBag","Bag_DuffelBagTINT","Bag_FannyPackBack","Bag_FannyPackFront","Bag_FishingBasket","Bag_FluteCase","Bag_FoodCanned","Bag_FoodSnacks","Bag_FruitBasket","Bag_GardenBasket","Bag_GolfBag","Bag_GolfBag_Melee","Bag_HikingBag_Travel","Bag_HospitalBasket","Bag_InmateEscapedBag","Bag_JanitorToolbox","Bag_Laundry","Bag_LaundryHospital","Bag_LaundryLinen","Bag_Mail","Bag_MedicalBag","Bag_Military","Bag_MoneyBag","Bag_NormalHikingBag","Bag_PicnicBasket","Bag_Police","Bag_ProtectiveCaseBulkyAmmo","Bag_ProtectiveCaseBulkyAmmo_308","Bag_ProtectiveCaseBulkyAmmo_38","Bag_ProtectiveCaseBulkyAmmo_44","Bag_ProtectiveCaseBulkyAmmo_45","Bag_ProtectiveCaseBulkyAmmo_556","Bag_ProtectiveCaseBulkyAmmo_9mm","Bag_ProtectiveCaseBulkyAmmo_Hunting","Bag_ProtectiveCaseBulkyAmmo_ShotgunShells","Bag_ProtectiveCaseBulkyHazard","Bag_ProtectiveCaseBulkyMilitary_HAMRadio2","Bag_ProtectiveCaseBulky_Audio","Bag_ProtectiveCaseBulky_HAMRadio1","Bag_ProtectiveCaseBulky_SCBA","Bag_ProtectiveCaseBulky_Survivalist","Bag_ProtectiveCaseMilitary_Tools","Bag_ProtectiveCaseSmallMilitary_FirstAid","Bag_ProtectiveCaseSmallMilitary_Pistol1","Bag_ProtectiveCaseSmallMilitary_WalkieTalkie","Bag_ProtectiveCaseSmall_Armorer","Bag_ProtectiveCaseSmall_Electronics","Bag_ProtectiveCaseSmall_FirstAid","Bag_ProtectiveCaseSmall_KeyCutting","Bag_ProtectiveCaseSmall_Pistol1","Bag_ProtectiveCaseSmall_Pistol2","Bag_ProtectiveCaseSmall_Pistol3","Bag_ProtectiveCaseSmall_Revolver1","Bag_ProtectiveCaseSmall_Revolver2","Bag_ProtectiveCaseSmall_Revolver3","Bag_ProtectiveCaseSmall_Survivalist","Bag_ProtectiveCaseSmall_WalkieTalkie","Bag_ProtectiveCaseSmall_WalkieTalkiePolice","Bag_ProtectiveCase_Survivalist","Bag_ProtectiveCase_Tools","Bag_RifleCaseCloth","Bag_RifleCaseCloth2","Bag_RifleCaseClothCamo","Bag_RifleCaseGreen","Bag_RifleCaseGreen2","Bag_RifleCase_Police","Bag_RifleCase_Police2","Bag_RifleCase_Police3","Bag_SWAT","Bag_Satchel","Bag_SatchelPhoto","Bag_Satchel_Fishing","Bag_Satchel_Leather","Bag_Satchel_Mail","Bag_Satchel_Medical","Bag_Satchel_Military","Bag_SaxophoneCase","Bag_Schoolbag","Bag_Schoolbag_Kids","Bag_Schoolbag_Patches","Bag_Schoolbag_Travel","Bag_SewingBasket","Bag_Sheriff","Bag_ShotgunBag","Bag_ShotgunCaseCloth","Bag_ShotgunCaseCloth2","Bag_ShotgunCaseGreen","Bag_ShotgunCase_Police","Bag_ShotgunDblBag","Bag_ShotgunDblSawnoffBag","Bag_ShotgunSawnoffBag","Bag_Skill_Maintenance_DuffelBag","Bag_SurvivorBag","Bag_TennisBag","Bag_ToolBag","Bag_TrashBag","Bag_TreasureBag","Bag_TrumpetCase","Bag_ViolinCase","Bag_WeaponBag","Bag_WorkerBag","Briefcase","Briefcase_Money","Handbag","Purse","Satchel","Wallet"}
local function section(name, fn)
  local ok, err = pcall(fn)
  ctx.emit({kind="section", name=name, ok=ok, err=ok and nil or tostring(err)})
end
local function inline(name, fn)   -- sections that tick cannot sit inside a pcall (no yield across it)
  fn()
  ctx.emit({kind="section", name=name, ok=true})
end
-- rooms present
local rooms, roomList = {}, {}
for x = px - 45, px + 45 do for y = py - 45, py + 45 do
  local sq = cell:getGridSquare(x, y, 0)
  if sq and sq:getRoom() then
    local n = sq:getRoom():getName()
    if not rooms[n] then rooms[n] = {}; roomList[#roomList + 1] = n end
    local b = sq:getBuilding()
    local seen = false
    for _, q in ipairs(rooms[n]) do if q:getBuilding() == b then seen = true end end
    if not seen and #rooms[n] < 12 then rooms[n][#rooms[n] + 1] = sq end
  end
end end
table.sort(roomList)
local rcount = {}
for _, n in ipairs(roomList) do rcount[#rcount + 1] = n .. ":" .. #rooms[n] end
ctx.emit({kind="rooms", list=rcount, px=px, py=py})
local anyRoom = rooms.bedroom and rooms.bedroom[1] or rooms[roomList[1]][1]
local synthDefs = {}   -- cont -> dist, installed in every present room and in "all"
local function installSynthetic()
  for _, rn in ipairs(roomList) do
    D[rn] = D[rn] or {}
    for cont, dist in pairs(synthDefs) do D[rn][cont] = dist end
  end
  D.all = D.all or {}
  for cont, dist in pairs(synthDefs) do D.all[cont] = dist end
  ItemPicker.Parse()
end
local function plain(rolls, flat, extra)
  local d = {rolls=rolls, items=flat, junk={rolls=1, items={}}}
  if extra then for k, v in pairs(extra) do d[k] = v end end
  return d
end
local function fillOnce(c, sq, rd)
  if rd then rd:getProceduralSpawnedContainer():clear() end
  c:removeAllItems()
  ItemPicker.fillContainer(c, bot)
  local items = c:getItems()
  local list = {}
  for i = 0, items:size() - 1 do list[#list + 1] = items:get(i):getFullType() end
  return list
end
local function sample(sq, cont, n, keepCounters, capacity)
  local c = ItemContainer.new(cont, sq, nil)
  c:setSourceGrid(sq)
  if capacity then c:setCapacity(capacity) end
  local rd = sq:getRoom() and sq:getRoom():getRoomDef() or nil
  local tally = {}
  local ordered = {}
  for k = 1, n do
    local list = fillOnce(c, sq, (not keepCounters) and rd or nil)
    if keepCounters and k == 1 and rd then rd:getProceduralSpawnedContainer():clear() end
    local key = table.concat(list, ",")
    tally[key] = (tally[key] or 0) + 1
  end
  return tally
end

-- ------------------------------------------------------------------ A. hash order
local hashKeys = {}
for i, hs in ipairs(HASH_SETS) do
  local cont = "pzrh" .. hs.k
  local procList = {}
  for j, name in ipairs(hs.names) do
    procList[#procList + 1] = {name=name, min=0, max=99, weightChance=hs.weights[j]}
    PL[name] = {rolls=1, items={ITEMS[j], 1000}, junk={rolls=1, items={}}}
  end
  synthDefs[cont] = {procedural=true, procList=procList}
end
-- B. capacity: plain lists with certain items in a fixed order
local CAPS = {
  a = {"Base.Axe", "Base.Pen", "Base.Hammer", "Base.Pen", "Base.Crowbar", "Base.Pen"},
  b = {"Base.Pen", "Base.Pen", "Base.Axe", "Base.Pen", "Base.Hammer"},
  c = {"Base.Hammer", "Base.Axe", "Base.Hammer", "Base.Axe"},
}
for key, lst in pairs(CAPS) do
  for _, rolls in ipairs({1, 2}) do
    local flat = {}
    for _, it in ipairs(lst) do flat[#flat + 1] = it; flat[#flat + 1] = 1000 end
    synthDefs["pzrcap" .. key .. rolls] = plain(rolls, flat)
  end
end
-- C. conditions
local TILE1, TILE2 = "location_shop_accessories_01_0", "fixtures_sinks_01_0"
local function proc3(extraEntry)
  local pl = {{name="PzrNA", min=0, max=99, weightChance=1}, {name="PzrNC", min=0, max=99, weightChance=1}}
  if extraEntry then table.insert(pl, 2, extraEntry) end
  return {procedural=true, procList=pl}
end
PL.PzrNA = {rolls=1, items={"Base.Pen", 1000}, junk={rolls=1, items={}}}
PL.PzrNC = {rolls=1, items={"Base.Pencil", 1000}, junk={rolls=1, items={}}}
PL.PzrFB = {rolls=1, items={"Base.Eraser", 1000}, junk={rolls=1, items={}}}
PL.PzrFD = {rolls=1, items={"Base.Bandage", 1000}, junk={rolls=1, items={}}}
PL.PzrDue = {rolls=1, items={"Base.Lighter", 1000}, junk={rolls=1, items={}}}
synthDefs.pzrtile = proc3({name="PzrFB", min=0, max=99, weightChance=1, forceForTiles=TILE1 .. ";" .. TILE2})
synthDefs.pzrtile2 = {procedural=true, procList={{name="PzrFB", min=0, max=99, weightChance=1, forceForTiles=TILE1}, {name="PzrFD", min=0, max=99, weightChance=1, forceForTiles=TILE2}, {name="PzrNA", min=0, max=99, weightChance=1}}}
synthDefs.pzrzone = proc3({name="PzrFB", min=0, max=99, weightChance=1, forceForZones="PzrZoneT"})
synthDefs.pzrzonen = proc3({name="PzrFB", min=0, max=99, weightChance=1, forceForZones="PzrZoneN"})
synthDefs.pzrzone0 = proc3({name="PzrFB", min=0, max=0, weightChance=1, forceForZones="PzrZoneT"})
synthDefs.pzrzone2 = proc3({name="PzrFB", min=0, max=2, weightChance=1, forceForZones="PzrZoneT"})
synthDefs.pzrdue = {procedural=true, procList={{name="PzrDue", min=1, max=99, weightChance=1}, {name="PzrNA", min=0, max=99, weightChance=1}, {name="PzrNC", min=0, max=99, weightChance=1}}}
synthDefs.pzrduetile = {procedural=true, procList={{name="PzrDue", min=1, max=99, weightChance=1}, {name="PzrFB", min=0, max=99, weightChance=1, forceForTiles=TILE1}, {name="PzrNC", min=0, max=99, weightChance=1}}}
-- room conditions: one list forced by a room the building has, one by a room it has not
synthDefs.pzrroom = {procedural=true, procList={{name="PzrNA", min=0, max=99, weightChance=1}, {name="PzrFB", min=0, max=99, weightChance=1, forceForRooms="__ROOM_HAVE__"}, {name="PzrFD", min=0, max=99, weightChance=1, forceForRooms="pzrnoroom;pzrnoroom2"}}}
synthDefs.pzritems = proc3({name="PzrFB", min=98, max=99, weightChance=1, forceForItems=TILE1})
-- D. bags: certain bags of each kind that has a list of its own
for i, bagName in ipairs(BAG_TOPS) do
  synthDefs["pzrbag" .. i] = plain(1, {"Base." .. bagName, 1000})
end
-- E. rural: a plain list on "all" with one item of chance 50 (a fraction of 10,000 after the multipliers)
synthDefs.pzrrural = plain(1, {"Base.Pen", 50})
-- install what is known so far; the room condition list needs the building's room names, filled in below
local function installAll()
  local haveRoom = "pzrnone"
  local b = anyRoom:getBuilding()
  if b then
    local rs = b:getDef():getRooms()
    for i = 0, rs:size() - 1 do if rs:get(i):getName() ~= anyRoom:getRoom():getName() then haveRoom = rs:get(i):getName(); break end end
  end
  synthDefs.pzrroom.procList[2].forceForRooms = haveRoom
  ctx.emit({kind="roomcond_setup", have=haveRoom, room=anyRoom:getRoom():getName()})
  installSynthetic()
end
section("install", installAll)

section("hash", function()
  for _, hs in ipairs(HASH_SETS) do
    local t = sample(anyRoom, "pzrh" .. hs.k, 6000)
    ctx.emit({kind="hash", k=hs.k, names=hs.names, weights=hs.weights, items=(function() local r = {} for j = 1, hs.k do r[j] = ITEMS[j] end return r end)(), tally=t, room=anyRoom:getRoom():getName()})
  end
end)

section("capacity", function()
  for key, lst in pairs(CAPS) do
    for _, rolls in ipairs({1, 2}) do
      for _, cap in ipairs({0.5, 1, 1.5, 2, 3, 4, 5, 8, 20}) do
        local t = sample(anyRoom, "pzrcap" .. key .. rolls, 3, false, cap)
        ctx.emit({kind="cap", list=key, rolls=rolls, cap=cap, order=lst, tally=t})
      end
    end
  end
end)

section("conditions", function()
  local sq = anyRoom
  local function addTile(s, sprite) local o = IsoObject.new(cell, s, sprite); s:AddTileObject(o); return o end
  local function dropTile(s, o) s:RemoveTileObject(o) end
  local function neighbour()
    for dx = -3, 3 do for dy = -3, 3 do
      local s = cell:getGridSquare(sq:getX() + dx, sq:getY() + dy, 0)
      if s and s ~= sq and s:getRoom() == sq:getRoom() then return s end
    end end
  end
  local N = 600
  local function emit(label, t) ctx.emit({kind="cond", label=label, room=sq:getRoom():getName(), tally=t}) end
  emit("tile_absent", sample(sq, "pzrtile", N))
  local o = addTile(sq, TILE1); emit("tile_on_square", sample(sq, "pzrtile", N)); dropTile(sq, o)
  local nb = neighbour()
  if nb then local o2 = addTile(nb, TILE1); emit("tile_on_neighbour", sample(sq, "pzrtile", N)); dropTile(nb, o2) end
  local o3 = addTile(sq, TILE2); emit("tile_second_name", sample(sq, "pzrtile", N)); dropTile(sq, o3)
  local a, b = addTile(sq, TILE1), addTile(sq, TILE2)
  emit("two_tiles_list1_first", sample(sq, "pzrtile2", N)); dropTile(sq, a); dropTile(sq, b)
  local o4 = addTile(sq, TILE2); emit("tile2_only", sample(sq, "pzrtile2", N)); dropTile(sq, o4)
  -- zones: by type and by name
  local mg = getWorld():getMetaGrid()
  local function withZone(name, ztype, fn)
    local z = mg:registerZone(name, ztype, sq:getX() - 1, sq:getY() - 1, 0, 3, 3)
    local ok, e = pcall(fn)
    mg:removeZone(z)
    if not ok then error(e) end
  end
  emit("zone_absent", sample(sq, "pzrzone", N))
  withZone("PzrZoneN", "PzrZoneT", function()
    emit("zone_by_type", sample(sq, "pzrzone", N))
    emit("zone_by_name", sample(sq, "pzrzonen", N))
    emit("zone_max0", sample(sq, "pzrzone0", N))
    emit("zone_max2_first_fills", sample(sq, "pzrzone2", 6, true))
  end)
  -- due list and a forced list together
  emit("due_only", sample(sq, "pzrdue", N))
  local o5 = addTile(sq, TILE1); emit("due_and_tile", sample(sq, "pzrduetile", N)); dropTile(sq, o5)
  emit("due_no_tile", sample(sq, "pzrduetile", N))
  emit("room_have", sample(sq, "pzrroom", N))
  -- forced by an item (tile) elsewhere in the room, min 98
  if nb then local o6 = addTile(nb, TILE1); emit("items_in_room", sample(sq, "pzritems", N)); dropTile(nb, o6) end
  emit("items_absent", sample(sq, "pzritems", N))
end)

inline("bags", function()
  for i, bagName in ipairs(BAG_TOPS) do
    local c = ItemContainer.new("pzrbag" .. i, anyRoom, nil)
    c:setSourceGrid(anyRoom)
    local rd = anyRoom:getRoom():getRoomDef()
    local inner, bagsMade, fills, sizes = {}, 0, 150, {}
    for k = 1, fills do
      rd:getProceduralSpawnedContainer():clear()
      c:removeAllItems()
      ItemPicker.fillContainer(c, bot)
      local items = c:getItems()
      for j = 0, items:size() - 1 do
        local it = items:get(j)
        if it:IsInventoryContainer() then
          bagsMade = bagsMade + 1
          local sub = it:getInventory():getItems()
          sizes[#sizes + 1] = sub:size()
          for q = 0, sub:size() - 1 do local ft = sub:get(q):getFullType(); inner[ft] = (inner[ft] or 0) + 1 end
        end
      end
    end
    ctx.emit({kind="bag", bag=bagName, fills=fills, bags=bagsMade, inner=inner, n_items_per_bag=sizes})
    if i % 6 == 0 then ctx.tick(1) end
  end
end)
ctx.tick(1)

-- ------------------------------------------------------------------ lists.002: two pairs in many buildings
inline("pairs", function()
  for _, pr in ipairs({{"garagestorage", "shelves"}, {"livingroom", "desk"}, {"livingroom", "shelves"}, {"garagestorage", "metal_shelves"}}) do
    for bi, sq in ipairs(rooms[pr[1]] or {}) do
      local c = ItemContainer.new(pr[2], sq, nil)
      c:setSourceGrid(sq)
      local rd = sq:getRoom():getRoomDef()
      local tally, n = {}, 3000
      for k = 1, n do
        rd:getProceduralSpawnedContainer():clear()
        c:removeAllItems()
        ItemPicker.fillContainer(c, bot)
        local items = c:getItems()
        for j = 0, items:size() - 1 do local ft = items:get(j):getFullType(); tally[ft] = (tally[ft] or 0) + 1 end
      end
      local sprites, brooms = {}, {}
      local objs = sq:getObjects()
      for i = 0, objs:size() - 1 do local sp = objs:get(i):getSprite(); if sp and sp:getName() then sprites[#sprites + 1] = sp:getName() end end
      local b = sq:getBuilding()
      if b then local rs = b:getDef():getRooms(); for i = 0, rs:size() - 1 do brooms[#brooms + 1] = rs:get(i):getName() end end
      local zones = {}
      pcall(function() local zs = getZones(sq:getX(), sq:getY(), 0); for i = 0, zs:size() - 1 do zones[#zones + 1] = tostring(zs:get(i):getType()) .. ":" .. tostring(zs:get(i):getName()) end end)
      ctx.emit({kind="pair2", room=pr[1], cont=pr[2], building=bi, n=n, tally=tally, sprites=sprites, zones=zones, brooms=brooms, x=sq:getX(), y=sq:getY()})
      ctx.tick(1)
    end
  end
end)

-- ------------------------------------------------------------------ rural: world-age reduction on squares by region
section("rural_squares", function()
  local out = {}
  local tries = {}
  for x = 4000, 14500, 700 do for y = 3000, 12900, 700 do tries[#tries + 1] = {x, y} end end
  local okc, errc = 0, nil
  for _, xy in ipairs(tries) do
    local ok, sq = pcall(function() return cell:getOrCreateGridSquare(xy[1], xy[2], 0) end)
    if ok and sq then
      okc = okc + 1
      local rok, region = pcall(function() return ItemPicker.getSquareRegion(sq) end)
      out[#out + 1] = {x=xy[1], y=xy[2], region=rok and tostring(region) or "err"}
    else errc = tostring(sq) end
  end
  ctx.emit({kind="rural_squares", ok=okc, tried=#tries, err=errc, squares=out})
end)

-- ------------------------------------------------------------------ chunk-load survey of real containers
section("survey", function()
  local rows = {}
  local wanted = {freezer=true, fridge=true}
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
            if wanted[cont:getType()] then
              local sp = o:getSprite() and o:getSprite():getName() or "?"
              local row = {x=x, y=y, idx=ci, of=n, type=cont:getType(), n=cont:getItems():size(), sprite=sp, room=sq:getRoom() and sq:getRoom():getName() or "", cap=cont:getCapacity()}
              pcall(function() row.explored = cont:isExplored() end)
              pcall(function() row.looted = cont:isHasBeenLooted() end)
              if sq:getRoom() then
                local rd = sq:getRoom():getRoomDef()
                local c2 = ItemContainer.new(cont:getType(), sq, nil); c2:setSourceGrid(sq)
                local tot = 0
                for k = 1, 60 do rd:getProceduralSpawnedContainer():clear(); c2:removeAllItems(); ItemPicker.fillContainer(c2, bot); tot = tot + c2:getItems():size() end
                row.refill_mean = tot / 60
              end
              rows[#rows + 1] = row
            end
          end
        end
      end
    end
  end end
  ctx.emit({kind="survey", rows=rows})
end)
ctx.emit({kind="lt2_done"})
