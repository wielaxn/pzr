-- S2 probe 2: the first-slice actions run through the real queue and the player's own update: ticks used, callback order, events and the state they leave
-- (spec/sim/timed-actions.md TA3 to TA9, TA30 to TA52). Server script; receives ctx; one JSON line per observation. Script-made players beside the bot.
-- The Lua queue's per-tick check is driven by hand (queue:tick()) because no server tick runs while this script does.
local ctx = ...
local bot = ctx.player()
local gt = getGameTime()
local function B(b) return b and "t" or "f" end
local function E(tag, t) t = t or {} t.tag = tag ctx.emit(t) end
local function sect(name, fn) local ok, err = pcall(fn) if not ok then E("section_error", {section = name, err = tostring(err):sub(1, 160)}) end end
local function fresh(dx) local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + (dx or 3), bot:getY(), 0) return p end
local function item(name, w) local ok, it = pcall(instanceItem, name) if ok and it then if w then it:setActualWeight(w) end return it end end
local function ty(x) if x == nil then return "nil" end local ok, v = pcall(function() return x:getFullType() end) return ok and v or tostring(x) end
local function list(c) local t = {} local it = c:getItems() for i = 0, it:size() - 1 do t[#t + 1] = ty(it:get(i)) end return table.concat(t, ",") end
local function worn(p) local t = {} local w = p:getWornItems() for i = 0, w:size() - 1 do t[#t + 1] = ty(w:get(i):getItem()) end return table.concat(t, ",") end
if not ISInventoryPage then ISInventoryPage = {} end
if not getPlayerInventory then getPlayerInventory = function() return {refreshBackpacks = function() end} end end
if not getPlayerLoot then getPlayerLoot = function() return {setForceSelectedContainer = function() end, selectButtonForContainer = function() end} end end
if not getPlayerData then getPlayerData = function() return nil end end
if not getPlayerHotbar then getPlayerHotbar = function() return {isItemAttached = function() return false end, reloadIcons = function() end, attachedItems = {}} end end
local M0 = gt:getMultiplier()
local function setspeed(x) gt:setMultiplier(1.0) gt:setMultiplier(x / gt:getMultiplier()) end
setspeed(1.0)
E("speed", {before = M0, now = gt:getMultiplier()})
for _, f in ipairs({"ISBaseTimedAction", "ISTimedActionQueue", "ISTransferAction", "ISInventoryTransferAction", "ISWearClothing", "ISEquipWeaponAction", "ISUnequipAction",
  "ISDropWorldItemAction", "ISGrabItemAction", "ISEatFoodAction", "ISTakePillAction", "ISReadABook", "ISOpenContainerTimedAction"}) do pcall(require, "TimedActions/" .. f) end

-- error catcher on the callbacks whose failure would end an action silently (the engine protects every callback call)
local seen = {}
local function watch(label, cls, name)
  local f = cls[name]
  if not f then return end
  cls[name] = function(...)
    local res = {pcall(f, ...)}
    if not res[1] then
      seen[label .. name] = (seen[label .. name] or 0) + 1
      if seen[label .. name] <= 2 then E("callback_error", {cls = label, name = name, err = tostring(res[2]):sub(1, 200)}) end
      error(res[2], 0)
    end
    return unpack(res, 2)
  end
end
for _, w in ipairs({{"grab", ISGrabItemAction, "perform"}, {"grab", ISGrabItemAction, "transferItem"}, {"open", ISOpenContainerTimedAction, "perform"}, {"wear", ISWearClothing, "perform"},
  {"equip", ISEquipWeaponAction, "perform"}, {"xfer", ISInventoryTransferAction, "perform"}, {"xfer", ISInventoryTransferAction, "update"}}) do
  if w[2] then watch(w[1], w[2], w[3]) end
end
local function count(c) local t, it = {}, c:getItems() for i = 0, it:size() - 1 do local k = ty(it:get(i)) t[k] = (t[k] or 0) + 1 end local o = {} for k, v in pairs(t) do o[#o + 1] = k .. "x" .. v end table.sort(o) return table.concat(o, ",") end

-- event log with the worn count at the moment the event fires
local log, cur = {}, nil
for _, n in ipairs({"OnEquipPrimary", "OnEquipSecondary", "OnClothingUpdated", "OnContainerUpdate", "onItemFall"}) do
  if Events[n] then Events[n].Add(function(...) log[#log + 1] = n .. "@" .. (cur and cur.tick or 0) .. (cur and cur.p and ("/worn" .. cur.p:getWornItems():size()) or "") end) end
end

-- run: queue the actions, update the player until the queue is empty or max ticks; emit the ticks and what the caller's snapshot reads
local function run(tag, p, make, max, snap)
  log = {}
  cur = {tick = 0, p = p}
  local q = ISTimedActionQueue.getTimedActionQueue(p)
  local ok, err = pcall(make)
  if not ok then E(tag, {err = tostring(err):sub(1, 140)}) return end
  local acts, n = p:getCharacterActions(), 0
  local head = q.queue[1]
  local row = {maxTime = head and head.maxTime, engineStack0 = acts:size(), queue0 = #q.queue, mult = gt:getMultiplier()}
  while n < max and (acts:size() > 0 or #q.queue > 0) do
    n = n + 1 cur.tick = n
    pcall(function() p:update() end)
    pcall(function() q:tick() end)
  end
  row.ticks, row.stack = n, acts:size() row.queue = #q.queue row.events = table.concat(log, " ")
  if snap then local ok2, s = pcall(snap) row.state = tostring(s):sub(1, 220) end
  E(tag, row)
end

-- 1. callback order with a custom pair of actions: where the next action's start falls against the first one's perform and complete
sect("order", function()
  local seq = {}
  local Act = ISBaseTimedAction:derive("PzrOrder")
  function Act:isValid() return self.valid ~= false end
  function Act:waitToStart() return false end
  function Act:start() seq[#seq + 1] = self.name .. ".start" end
  function Act:update() end
  function Act:perform() seq[#seq + 1] = self.name .. ".perform" ISBaseTimedAction.perform(self) end
  function Act:complete() seq[#seq + 1] = self.name .. ".complete" return true end
  function Act:stop() seq[#seq + 1] = self.name .. ".stop" ISBaseTimedAction.stop(self) end
  function Act:new(c, name, t, valid) local o = ISBaseTimedAction.new(self, c) o.name, o.maxTime, o.stopOnWalk, o.stopOnRun, o.valid = name, t, false, false, valid return o end
  local p = fresh(3)
  run("order.pair", p, function() ISTimedActionQueue.add(Act:new(p, "A", 3)) ISTimedActionQueue.add(Act:new(p, "B", 2)) end, 20, function() return table.concat(seq, " ") end)
  seq = {}
  local p2 = fresh(4)
  run("order.invalid_at_begin", p2, function() ISTimedActionQueue.add(Act:new(p2, "A", 3, false)) ISTimedActionQueue.add(Act:new(p2, "B", 2)) end, 20, function() return table.concat(seq, " ") end)
  -- where start falls (inside the add call or at the first update), and the result rules of isValid and waitToStart
  seq = {}
  local ps = fresh(15)
  ISTimedActionQueue.add(Act:new(ps, "A", 3))
  E("order.start_at_add", {seq = table.concat(seq, " "), stack = ps:getCharacterActions():size()})
  ps:StopAllActionQueue()
  local ActNil, ActTrue, ActNum = Act:derive("PzrNil"), Act:derive("PzrTrue"), Act:derive("PzrNum")
  function ActNil:waitToStart() end
  function ActTrue:waitToStart() return true end
  function ActNum:isValid() return 1 end
  for i, cls in ipairs({ActNil, ActTrue, ActNum}) do
    seq = {}
    local pc = fresh(16 + i)
    run("order.result_rule." .. cls.Type, pc, function() ISTimedActionQueue.add(cls:new(pc, "A", 3)) end, 6, function() return table.concat(seq, " ") end)
  end
  -- a parentless world container: does a transfer into it begin?
  local pw = fresh(20)
  local nw = item("Base.Nails", 1) pw:getInventory():AddItem(nw)
  local cw = ItemContainer.new("crate", nil, nil)
  local aw = ISInventoryTransferAction:new(pw, nw, pw:getInventory(), cw)
  E("order.parentless_crate", {valid = B(aw:isValid()), exist = B(cw:isExistYet())})
  seq = {}
  local p3 = fresh(5)
  run("order.stop_head_drops_queue", p3, function() ISTimedActionQueue.add(Act:new(p3, "A", 50)) ISTimedActionQueue.add(Act:new(p3, "B", 2)) p3:update() p3:StopAllActionQueue() end, 5, function() return table.concat(seq, " ") end)
end)

-- 2. transfer through the clock: one item, three different items, a bulk of small items of one type, and the stop flags
sect("transfer", function()
  local p = fresh(6)
  local inv = p:getInventory()
  local bag = item("Base.Bag_Schoolbag") inv:AddItem(bag)
  local bin = bag:getInventory()
  local function T(it, src, dst) return ISInventoryTransferAction:new(p, it, src, dst) end
  local a = item("Base.Hammer", 1) inv:AddItem(a)
  run("xfer.one", p, function() ISTimedActionQueue.add(T(a, inv, bin)) end, 400, function() return "bag=" .. list(bin) end)
  local b, c, d = item("Base.Hammer", 1), item("Base.Axe", 1), item("Base.Crowbar", 1)
  for _, it in ipairs({b, c, d}) do inv:AddItem(it) end
  E("xfer.weights", {hammer = a:getActualWeight(), b = b:getActualWeight(), axe = c:getActualWeight(), crowbar = d:getActualWeight(), nails = item("Base.Nails"):getActualWeight()})
  run("xfer.three_distinct", p, function() for _, it in ipairs({b, c, d}) do ISTimedActionQueue.add(T(it, inv, bin)) end end, 1500, function() return "bag=" .. list(bin) end)
  local nails = {}
  for i = 1, 25 do local n = item("Base.Nails") if n then nails[#nails + 1] = n inv:AddItem(n) end end
  run("xfer.small_bulk_25", p, function() for _, n in ipairs(nails) do ISTimedActionQueue.add(T(n, inv, bin)) end end, 1500, function() return "bag=" .. count(bin) end)
  -- a world container: a bag lying on the floor (a parentless container also answers as existing)
  local sq = getCell():getGridSquare(math.floor(p:getX()), math.floor(p:getY()), 0)
  local fbag = item("Base.Bag_Schoolbag") sq:AddWorldInventoryItem(fbag, 0.5, 0.5, 0)
  local crate = fbag:getInventory()
  local e = item("Base.Nails", 1) inv:AddItem(e)
  run("xfer.to_world_container", p, function() ISTimedActionQueue.add(T(e, inv, crate)) end, 400, function() return "crate=" .. count(crate) .. " inv_has=" .. B(inv:contains(e)) end)
  for _, call in ipairs({"StopAllActionQueueWalking", "StopAllActionQueueAiming", "StopAllActionQueueRunning"}) do
    local q = fresh(13)
    local n1 = item("Base.Nails", 1) q:getInventory():AddItem(n1)
    run("xfer.stop_world_container." .. call, q, function() ISTimedActionQueue.add(ISInventoryTransferAction:new(q, n1, q:getInventory(), crate)) q:update() q[call](q) end, 400, function() return "crate=" .. count(crate) .. " inv_has=" .. B(q:getInventory():contains(n1)) .. " stack=" .. q:getCharacterActions():size() end)
  end
  for _, call in ipairs({"StopAllActionQueueWalking", "StopAllActionQueueAiming", "StopAllActionQueueRunning"}) do
    local q = fresh(14)
    local qb = item("Base.Bag_Schoolbag") q:getInventory():AddItem(qb)
    local n1 = item("Base.Nails", 1) q:getInventory():AddItem(n1)
    run("xfer.stop_bag." .. call, q, function() ISTimedActionQueue.add(ISInventoryTransferAction:new(q, n1, q:getInventory(), qb:getInventory())) q:update() q[call](q) end, 400, function() return "bag=" .. count(qb:getInventory()) .. " inv_has=" .. B(q:getInventory():contains(n1)) .. " stack=" .. q:getCharacterActions():size() end)
  end
  pcall(function() sq:removeWorldObject(fbag:getWorldItem()) end)
end)

-- 3. equip, unequip, wear: the hands, the worn list and the events with the worn count at each event
sect("equip", function()
  local p = fresh(7)
  local inv = p:getInventory()
  local hammer, axe, knife = item("Base.Hammer"), item("Base.Axe"), item("Base.KitchenKnife")
  for _, it in ipairs({hammer, axe, knife}) do inv:AddItem(it) end
  local function hands() return "P=" .. ty(p:getPrimaryHandItem()) .. " S=" .. ty(p:getSecondaryHandItem()) .. " var=" .. tostring(p:getVariableString("Weapon")) end
  run("equip.primary", p, function() ISTimedActionQueue.add(ISEquipWeaponAction:new(p, hammer, 50, true, false)) end, 200, hands)
  run("equip.secondary_knife", p, function() ISTimedActionQueue.add(ISEquipWeaponAction:new(p, knife, 50, false, false)) end, 200, hands)
  run("equip.two_hand_axe_replaces", p, function() ISTimedActionQueue.add(ISEquipWeaponAction:new(p, axe, 50, true, true)) end, 200, hands)
  run("equip.already_equipped", p, function() ISTimedActionQueue.add(ISEquipWeaponAction:new(p, axe, 50, true, true)) end, 200, hands)
  run("unequip.axe", p, function() ISTimedActionQueue.add(ISUnequipAction:new(p, axe, 50)) end, 200, function() return hands() .. " inInv=" .. B(inv:contains(axe)) end)
  local shirt, hat = item("Base.Tshirt_DefaultTEXTURE_TINT"), item("Base.Hat_Fedora")
  for _, it in ipairs({shirt, hat}) do inv:AddItem(it) end
  run("wear.shirt", p, function() ISTimedActionQueue.add(ISWearClothing:new(p, shirt)) end, 200, function() return worn(p) end)
  run("wear.hat_then_takeoff_shirt", p, function() ISTimedActionQueue.add(ISWearClothing:new(p, hat)) ISTimedActionQueue.add(ISUnequipAction:new(p, shirt, 50)) end, 400, function() return worn(p) end)
end)

-- 4. drop to the floor, pick up from the floor
sect("floor", function()
  local p = fresh(8)
  local sq = getCell():getGridSquare(math.floor(p:getX()), math.floor(p:getY()), 0)
  local function floor() local w, t = sq:getWorldObjects(), {} for i = 0, w:size() - 1 do t[#t + 1] = ty(w:get(i):getItem()) end return table.concat(t, ",") end
  local it = item("Base.Nails", 1) p:getInventory():AddItem(it)
  run("drop.world_item", p, function() ISTimedActionQueue.add(ISDropWorldItemAction:new(p, it, sq, 0.5, 0.5, 0, 0, false)) end, 200, function() return "floor=" .. floor() .. " inInv=" .. B(p:getInventory():contains(it)) end)
  local wi = sq:getWorldObjects():size() > 0 and sq:getWorldObjects():get(0) or nil
  if wi then
    run("grab.from_floor", p, function() ISTimedActionQueue.add(ISGrabItemAction:new(p, wi, 30)) end, 200, function() return "floor=" .. floor() .. " inInv=" .. B(p:getInventory():contains(it)) end)
  end
  for _, n in ipairs({"Base.Nails", "Base.Nails", "Base.Crowbar"}) do local x = item(n, 1) sq:AddWorldInventoryItem(x, 0.3, 0.3, 0) end
  run("grab.two_merge", p, function()
    local w = sq:getWorldObjects()
    for i = 0, w:size() - 1 do ISTimedActionQueue.add(ISGrabItemAction:new(p, w:get(i), 30)) end
  end, 400, function() return "floor=" .. floor() .. " inv=" .. count(p:getInventory()) end)
  pcall(function() local w = sq:getWorldObjects() for i = w:size() - 1, 0, -1 do sq:removeWorldObject(w:get(i)) end end)
end)

-- 5. eat, pill, read (the effects are measured by eating.md; here the time and what the action leaves)
sect("consume", function()
  local p = fresh(9)
  local function stats() return string.format("hunger=%.3f boredom=%.3f unhappy=%.3f", p:getStats():get(CharacterStat.HUNGER), p:getStats():get(CharacterStat.BOREDOM), p:getStats():get(CharacterStat.UNHAPPINESS)) end
  local apple = item("Base.Apple") p:getInventory():AddItem(apple)
  p:getStats():set(CharacterStat.HUNGER, 0.6)
  run("eat.apple_half", p, function() ISTimedActionQueue.add(ISEatFoodAction:new(p, apple, 0.5)) end, 600, function() return stats() .. " left=" .. tostring(apple:getHungChange()) end)
  local pills = item("Base.Pills") p:getInventory():AddItem(pills)
  run("pill", p, function() ISTimedActionQueue.add(ISTakePillAction:new(p, pills)) end, 400, function() return "uses=" .. tostring(pills:getCurrentUsesFloat()) end)
  setspeed(4.5)
  local comic = item("Base.ComicBook") p:getInventory():AddItem(comic)
  run("read.comic_at_x4.5", p, function() ISTimedActionQueue.add(ISReadABook:new(p, comic)) end, 4000, function() return stats() .. " reading=" .. B(p:isReading()) end)
  setspeed(1.0)
end)

-- 6. the open container action: its perform builds the inventory window, so a server is expected to fail there; the error text is the observation
sect("open", function()
  local p = fresh(10)
  run("open_container", p, function() ISTimedActionQueue.add(ISOpenContainerTimedAction:new(p, ItemContainer.new("crate", nil, nil), 5, 0, 0)) end, 20)
end)
setspeed(M0)
