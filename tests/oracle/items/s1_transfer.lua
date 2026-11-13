-- S1 probe 4: moving an item between containers with the shipped transfer action (its constructor time, its validity test, the move itself)
-- and the floor limit of a drop. The action classes are the install's own Lua (client and shared folders), run on the server for a script-made player.
-- Server script; receives ctx; one JSON line per observation.
local ctx = ...
local bot = ctx.player()
local function E(tag, t) t = t or {} t.tag = tag ctx.emit(t) end
local function B(b) return b and "t" or "f" end
local function ty(x) if x == nil then return "nil" end local ok, v = pcall(function() return x:getFullType() end) if ok and v then return v end return tostring(x) end
local function list(c) local t = {} local it = c:getItems() for i = 0, it:size() - 1 do t[#t + 1] = ty(it:get(i)) end return table.concat(t, ",") end
local function sect(fn) local ok, err = pcall(fn) if not ok then ctx.emit({tag = "section_error", err = tostring(err):sub(1, 160)}) end end
local function fresh(dx, dy) return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + (dx or 3), bot:getY() + (dy or 0), 0) end

local loaded = {}
sect(function()
  ISInventoryPage = ISInventoryPage or {}
  ISInventoryPaneContextMenu = ISInventoryPaneContextMenu or {}
  for _, f in ipairs({"TimedActions/ISBaseTimedAction", "TimedActions/ISTimedActionQueue", "TimedActions/ISTransferAction", "TimedActions/ISInventoryTransferAction"}) do
    local ok, err = pcall(require, f)
    loaded[#loaded + 1] = f:match("[^/]+$") .. "=" .. B(ok)
  end
  E("transfer.loaded", {files = table.concat(loaded, ","), action = B(ISInventoryTransferAction ~= nil)})
end)

-- 1. the constructor's time: item weight, destination kind, traits; the stop flags
sect(function()
  local p = fresh(3)
  local inv = p:getInventory()
  local bag = instanceItem("Base.Bag_Schoolbag") inv:AddItem(bag)
  local floor = ItemContainer.new("floor", nil, nil)
  local free = ItemContainer.new("crate", nil, nil)
  local function t(tag, item, src, dst, extra)
    local ok, a = pcall(function() return ISInventoryTransferAction:new(p, item, src, dst) end)
    if not ok then E(tag, {err = tostring(a):sub(1, 100)}) return end
    local row = {maxTime = a.maxTime, stopOnWalk = B(a.stopOnWalk), stopOnRun = B(a.stopOnRun), looped = B(a.loopedAction), queued = #a.queueList}
    if extra then for k, v in pairs(extra) do row[k] = v end end
    E(tag, row)
  end
  for _, w in ipairs({0.1, 0.5, 1.0, 2.0, 3.0, 8.0}) do
    local it = instanceItem("Base.Nails") it:setActualWeight(w) inv:AddItem(it)
    t("transfer.time.inv_to_bag", it, inv, bag:getInventory(), {w = w})
    t("transfer.time.inv_to_floor", it, inv, floor, {w = w})
    t("transfer.time.inv_to_crate", it, inv, free, {w = w})
    free:AddItem(it) t("transfer.time.crate_to_inv", it, free, inv, {w = w})
    free:Remove(it) bag:getInventory():AddItem(it) t("transfer.time.bag_to_inv", it, bag:getInventory(), inv, {w = w})
    floor:AddItem(it) t("transfer.time.floor_to_inv", it, floor, inv, {w = w})
    floor:Remove(it) inv:Remove(it)
  end
  -- destination fullness: the ratio of carried weight to the maximum is part of the time for moves inside the inventory
  local it = instanceItem("Base.Nails") it:setActualWeight(1.0) inv:AddItem(it)
  t("transfer.time.fullness0", it, inv, bag:getInventory(), {carried = inv:getCapacityWeight(), maxw = inv:getMaxWeight(), bagfill = bag:getInventory():getCapacityWeight() / bag:getInventory():getMaxWeight()})
  for i = 1, 6 do local x = instanceItem("Base.Nails") x:setActualWeight(2.0) bag:getInventory():AddItem(x) end
  t("transfer.time.fullness6", it, inv, bag:getInventory(), {carried = inv:getCapacityWeight(), maxw = inv:getMaxWeight(), bagfill = bag:getInventory():getCapacityWeight() / bag:getInventory():getMaxWeight()})
  for i = 1, 3 do local x = instanceItem("Base.Nails") x:setActualWeight(2.0) bag:getInventory():AddItem(x) end
  t("transfer.time.fullness9", it, inv, bag:getInventory(), {carried = inv:getCapacityWeight(), maxw = inv:getMaxWeight(), bagfill = bag:getInventory():getCapacityWeight() / bag:getInventory():getMaxWeight()})
  -- explicit time argument and the favourite flag
  local ok, a = pcall(function() return ISInventoryTransferAction:new(p, it, inv, bag:getInventory(), 10) end)
  E("transfer.time.explicit", {maxTime = ok and a.maxTime or "err"})
  it:setFavorite(true)
  t("transfer.time.favorite_to_floor", it, inv, floor)
  t("transfer.time.favorite_to_bag", it, inv, bag:getInventory())
  it:setFavorite(false)
  -- traits
  for _, tr in ipairs({"DEXTROUS", "ALL_THUMBS"}) do
    local q = fresh(5)
    local okT = pcall(function() q:getCharacterTraits():add(CharacterTrait[tr]) end)
    local x = instanceItem("Base.Nails") x:setActualWeight(1.0) q:getInventory():AddItem(x)
    local bq = instanceItem("Base.Bag_Schoolbag") q:getInventory():AddItem(bq)
    local ok2, a2 = pcall(function() return ISInventoryTransferAction:new(q, x, q:getInventory(), bq:getInventory()) end)
    E("transfer.time.trait", {trait = tr, added = B(okT), has = B(q:hasTrait(CharacterTrait[tr])), maxTime = ok2 and a2.maxTime or "err"})
  end
end)

-- 2. the move itself: what the shipped transfer does to the containers, the hands and the worn list
sect(function()
  local p = fresh(4)
  local inv = p:getInventory()
  local bag = instanceItem("Base.Bag_Schoolbag") inv:AddItem(bag)
  local apple = instanceItem("Base.Apple") inv:AddItem(apple)
  local bin = bag:getInventory()
  local act = ISInventoryTransferAction:new(p, apple, inv, bin)
  E("move.valid_before", {valid = B(act:isValid())})
  act:transferItem(apple)
  E("move.inv_to_bag", {inv = list(inv), bag = list(bin), link = B(apple:getContainer() == bin)})
  local act2 = ISInventoryTransferAction:new(p, apple, bin, inv)
  act2:transferItem(apple)
  E("move.bag_to_inv", {inv = list(inv), bag = list(bin)})
  act2:transferItem(apple)
  E("move.already_there", {inv = list(inv), bag = list(bin)})
  -- a held item: moving it out of the character's inventory takes it out of the hands
  local bat = instanceItem("Base.BaseballBat") inv:AddItem(bat) p:setPrimaryHandItem(bat)
  local crate = ItemContainer.new("crate", nil, nil)
  local act3 = ISInventoryTransferAction:new(p, bat, inv, crate)
  act3:transferItem(bat)
  E("move.held_to_crate", {primary = ty(p:getPrimaryHandItem()), crate = list(crate), inv = list(inv)})
  -- a worn item moved into a bag
  local shirt = instanceItem("Base.Tshirt_DefaultTEXTURE_TINT") inv:AddItem(shirt) p:setWornItem(shirt:getBodyLocation(), shirt)
  local act4 = ISInventoryTransferAction:new(p, shirt, inv, bin)
  act4:transferItem(shirt)
  E("move.worn_to_bag", {worn = p:getWornItems():size(), bag = list(bin), is_worn = B(p:isEquipped(shirt))})
  -- validity: same container, no room, item not there
  local same = ISInventoryTransferAction:new(p, apple, inv, inv)
  E("move.valid_same", {valid = B(same:isValid())})
  local small = instanceItem("Base.Bag_Schoolbag")
  local fill = small:getInventory()
  for i = 1, 40 do local x = instanceItem("Base.Nails") x:setActualWeight(1.0) fill:AddItem(x) end
  local hm = instanceItem("Base.Nails") hm:setActualWeight(20) inv:AddItem(hm)
  local noroom = ISInventoryTransferAction:new(p, hm, inv, fill)
  E("move.valid_noroom", {valid = B(noroom:isValid()), contents = fill:getCapacityWeight(), cap = fill:getEffectiveCapacity(p)})
end)

-- 3. the floor: the limit of a drop on one square, and what the drop leaves
sect(function()
  local p = fresh(6, 3)
  local sq = getCell():getGridSquare(math.floor(p:getX()), math.floor(p:getY()), 0)
  p:setX(math.floor(p:getX()) + 0.5) p:setY(math.floor(p:getY()) + 0.5)
  local floorc = ItemContainer.new("floor", nil, nil)
  E("floor.container", {cap = floorc:getCapacity(), eff = floorc:getEffectiveCapacity(p), maxw = floorc:getMaxWeight(), total0 = sq:getTotalWeightOfItemsOnFloor(), square_ok = B(sq ~= nil), solid = B(sq:TreatAsSolidFloor())})
  local function drop(weight, tag)
    local it = instanceItem("Base.Nails") it:setActualWeight(weight) p:getInventory():AddItem(it)
    local act = ISInventoryTransferAction:new(p, it, p:getInventory(), floorc)
    local target = act:getNotFullFloorSquare(it)
    local same = target and (target == sq) or false
    local valid = act:isValid()
    if valid then act:transferItem(it) end
    E(tag, {w = weight, valid = B(valid), target = target and (target:getX() - sq:getX()) .. "," .. (target:getY() - sq:getY()) or "none", own_square = B(same), floor_total = sq:getTotalWeightOfItemsOnFloor(), count = sq:getWorldObjects():size()})
  end
  for i = 1, 12 do drop(4.0, "floor.drop4_" .. i) end
  drop(0.4, "floor.drop_small")
  drop(60, "floor.drop_big_when_full_here")
  -- clean the squares
  for dy = -1, 1 do for dx = -1, 1 do
    local s = getCell():getGridSquare(sq:getX() + dx, sq:getY() + dy, 0)
    if s then local w = s:getWorldObjects() for i = w:size() - 1, 0, -1 do pcall(function() s:removeWorldObject(w:get(i)) end) end end
  end end
  -- one item of weight above the floor capacity on an empty square
  local it = instanceItem("Base.Nails") it:setActualWeight(70) p:getInventory():AddItem(it)
  local act = ISInventoryTransferAction:new(p, it, p:getInventory(), floorc)
  E("floor.single_heavy", {valid = B(act:isValid()), w = 70})
  -- a bag on the floor counts with its contents; exact boundaries on one square
  for dy = -1, 1 do for dx = -1, 1 do
    local s = getCell():getGridSquare(sq:getX() + dx, sq:getY() + dy, 0)
    if s then local w = s:getWorldObjects() for i = w:size() - 1, 0, -1 do pcall(function() s:removeWorldObject(w:get(i)) end) end end
  end end
  local fb = instanceItem("Base.Bag_Schoolbag") for i = 1, 3 do local x = instanceItem("Base.Nails") x:setActualWeight(2.0) fb:getInventory():AddItem(x) end
  sq:AddWorldInventoryItem(fb, 0.5, 0.5, 0)
  E("floor.bag_contents", {total = sq:getTotalWeightOfItemsOnFloor(), bag_unequipped = fb:getUnequippedWeight(), objects = sq:getWorldObjects():size()})
  do local w = sq:getWorldObjects() for i = w:size() - 1, 0, -1 do pcall(function() sq:removeWorldObject(w:get(i)) end) end end
  local function limit(tag, onfloor, candidate)
    local base = instanceItem("Base.Nails") base:setActualWeight(onfloor) sq:AddWorldInventoryItem(base, 0.5, 0.5, 0)
    local c = instanceItem("Base.Nails") c:setActualWeight(candidate) p:getInventory():AddItem(c)
    local a = ISInventoryTransferAction:new(p, c, p:getInventory(), floorc)
    local here = a:getNotFullFloorSquare(c) == sq
    local other = a:getNotFullFloorSquare(c)
    E(tag, {onfloor = sq:getTotalWeightOfItemsOnFloor(), candidate = candidate, own_square = B(here), found = other and (other:getX() - sq:getX()) .. "," .. (other:getY() - sq:getY()) or "none"})
    local w = sq:getWorldObjects() for i = w:size() - 1, 0, -1 do pcall(function() sq:removeWorldObject(w:get(i)) end) end
    p:getInventory():Remove(c)
  end
  limit("floor.limit.49.5_plus_0.5", 49.5, 0.5)
  limit("floor.limit.49.5_plus_0.51", 49.5, 0.51)
  limit("floor.limit.50_plus_0.01", 50, 0.01)
  limit("floor.limit.50_plus_60", 50, 60)
  limit("floor.limit.40_plus_10", 40, 10)
  limit("floor.limit.40_plus_10.01", 40, 10.01)
  limit("floor.limit.0_plus_50", 0, 50)
  limit("floor.limit.0_plus_50.01", 0, 50.01)
  limit("floor.limit.30_plus_70", 30, 70)
  local a1 = instanceItem("Base.Nails") a1:setActualWeight(49.99) sq:AddWorldInventoryItem(a1, 0.5, 0.5, 0)
  local b1 = instanceItem("Base.Nails") b1:setActualWeight(0.01) p:getInventory():AddItem(b1)
  local act1 = ISInventoryTransferAction:new(p, b1, p:getInventory(), floorc)
  E("floor.boundary_49.99_plus_0.01", {total = sq:getTotalWeightOfItemsOnFloor(), valid_here = B(act1:getNotFullFloorSquare(b1) == sq)})
  local b2 = instanceItem("Base.Nails") b2:setActualWeight(0.02) p:getInventory():AddItem(b2)
  local act2 = ISInventoryTransferAction:new(p, b2, p:getInventory(), floorc)
  E("floor.boundary_49.99_plus_0.02", {valid_here = B(act2:getNotFullFloorSquare(b2) == sq)})
  -- the floor weight call as the engine answers it
  E("floor.weight_call", {total = sq:getTotalWeightOfItemsOnFloor(), count = sq:getWorldObjects():size()})
  local w = sq:getWorldObjects() for i = w:size() - 1, 0, -1 do pcall(function() sq:removeWorldObject(w:get(i)) end) end
end)

-- 4. picking an item up from the floor (the move out of the floor container)
sect(function()
  local p = fresh(8, 3)
  local sq = getCell():getGridSquare(math.floor(p:getX()), math.floor(p:getY()), 0)
  local it = instanceItem("Base.Nails")
  local wo = sq:AddWorldInventoryItem(it, 0.5, 0.5, 0)
  E("pickup.world", {world = tostring(it:getWorldItem()) .. "/" .. tostring(wo), count = sq:getWorldObjects():size(), container = tostring(it:getContainer())})
  local floorc = ItemContainer.new("floor", nil, nil)
  floorc:AddItem(it)
  local act = ISInventoryTransferAction:new(p, it, floorc, p:getInventory())
  E("pickup.time", {maxTime = act.maxTime})
  act:transferItem(it)
  E("pickup.after", {inv = list(p:getInventory()), count = sq:getWorldObjects():size(), world = tostring(it:getWorldItem()), floorlist = list(floorc)})
end)
