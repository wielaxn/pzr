-- S1 probe 7: which items a container takes (the accept rule) and which calls enforce it. The containers whose script names an accept
-- function (key rings, wallets and photo albums, ammo straps, the shoulder holster), a bag with none as the control, and what the calls
-- that put an item into a container do when the container refuses it.
-- Server script (tools/oracle/sim.py --script tests/oracle/items/s1_accept.lua --id s1_accept --bot); receives ctx; one JSON line per
-- observation. Item ids are random, so lines never carry an id: items are named by full type.
-- The same file must run on our host with the same lines (tests/oracle/items/check_s1.py --probe s1_accept compares them).
local ctx = ...
local function ty(x) if x == nil then return "nil" end local ok, v = pcall(function() return x:getFullType() end) if ok and v then return v end return tostring(x) end
local function B(b) return b and "t" or "f" end
local function E(tag, t) t = t or {} t.tag = tag ctx.emit(t) end
local function sect(fn) local ok, err = pcall(fn) if not ok then ctx.emit({tag = "section_error", err = tostring(err):sub(1, 120)}) end end
local function try(tag, fn) local ok, v = pcall(fn) if ok then E(tag, {v = tostring(v)}) else E(tag, {err = tostring(v):sub(1, 80)}) end end
local function call(o, m, ...) local ok, v = pcall(function(...) return o[m](o, ...) end, ...) if ok then return v == nil and "nil" or v end return "err" end

local bot = ctx.player()
local HOLDERS = {"Base.KeyRing", "Base.KeyRing_Large", "Base.Wallet", "Base.PhotoAlbum", "Base.AmmoStrap_Bullets", "Base.AmmoStrap_Shells",
  "Base.HolsterShoulder", "Base.Bag_Schoolbag"}

-- 1. the accept function and the category a container names, and the answer for every item of the build
sect(function()
  local all = getScriptManager():getAllItems()
  local names = {}
  for i = 0, all:size() - 1 do names[#names + 1] = all:get(i):getFullName() end
  table.sort(names)
  local candidates = {}
  for _, full in ipairs(names) do
    local ok, it = pcall(function() return instanceItem(full) end)
    if ok and it then candidates[#candidates + 1] = {full = full, item = it} end
  end
  for _, holder in ipairs(HOLDERS) do
    local h = instanceItem(holder)
    local c = h and h:getInventory()
    if not c then E("acc.holder", {holder = holder, err = "no container"}) else
      E("acc.names", {holder = holder, fn = tostring(call(c, "getAcceptItemFunction")), cat = tostring(call(c, "getOnlyAcceptCategory")),
        type = tostring(c:getType()), cap = c:getCapacity()})
      local allowed, refused = {}, {}
      local roomy, noroom = {}, {}
      for _, cand in ipairs(candidates) do
        if c:isItemAllowed(cand.item) then allowed[#allowed + 1] = cand.full else refused[#refused + 1] = cand.full end
        if holder == "Base.Bag_Schoolbag" then -- the control: the room of a bag with no rule depends on the random weights of fish
        elseif call(c, "hasRoomFor", bot, cand.item) == true then roomy[#roomy + 1] = cand.full else noroom[#noroom + 1] = cand.full end
      end
      local small = #allowed <= #refused
      local listing = small and allowed or refused
      E("acc.set", {holder = holder, allowed = #allowed, refused = #refused, listing = small and "allowed" or "refused", items = table.concat(listing, ",")})
      local few = #roomy <= #noroom
      if holder ~= "Base.Bag_Schoolbag" then E("acc.room", {holder = holder, hasroom = #roomy, listing = few and "room" or "noroom", items = table.concat(few and roomy or noroom, ",")}) end
    end
  end
end)

-- 1b. the animal item: which containers take it
sect(function()
  local animal = instanceItem("Base.Animal")
  local function row(name, c) E("acc.animal", {holder = name, allowed = B(call(c, "isItemAllowed", animal)), room = B(call(c, "hasRoomFor", bot, animal))}) end
  for _, holder in ipairs({"Base.Bag_Schoolbag", "Base.KeyRing", "Base.Wallet", "Base.Bag_DuffelBag", "Base.Bag_ToolBag", "Base.Purse"}) do
    local h = instanceItem(holder)
    if h and h:getInventory() then row(holder, h:getInventory()) end
  end
  row("free", ItemContainer.new())
  row("player", bot:getInventory())
end)

-- 2. what the calls that put an item into a container do when the container refuses it (a key ring, a battery and a key)
sect(function()
  local function ring() return instanceItem("Base.KeyRing"):getInventory() end
  local function n(c) return c:getItems():size() end
  local c = ring()
  try("add.refused.object", function() local r = c:AddItem(instanceItem("Base.Battery")) return ty(r) .. " n=" .. n(c) end)
  try("add.refused.text", function() local r = c:AddItem("Base.Battery") return ty(r) .. " n=" .. n(c) end)
  try("add.refused.addItem", function() local r = c:addItem(instanceItem("Base.Battery")) return ty(r) .. " n=" .. n(c) end)
  try("add.refused.DoAddItem", function() local r = c:DoAddItem(instanceItem("Base.Battery")) return ty(r) .. " n=" .. n(c) end)
  try("add.refused.DoAddItemBlind", function() local r = c:DoAddItemBlind(instanceItem("Base.Battery")) return ty(r) .. " n=" .. n(c) end)
  try("add.refused.AddItems.text", function() local r = c:AddItems("Base.Battery", 2) return r:size() .. " n=" .. n(c) end)
  try("add.refused.AddItems.item", function() local r = c:AddItems(instanceItem("Base.Battery"), 2) return r:size() .. " n=" .. n(c) end)
  try("add.accepted.object", function() local r = c:AddItem(instanceItem("Base.Key1")) return ty(r) .. " n=" .. n(c) end)
  try("add.accepted.text", function() local r = c:AddItem("Base.Key1") return ty(r) .. " n=" .. n(c) end)
  E("add.list", {items = (function() local t = {} for i = 0, n(c) - 1 do t[#t + 1] = ty(c:getItems():get(i)) end return table.concat(t, ",") end)()})
  -- the refusal does not change what the call returns for an item already held, and a held item is not moved out of its container
  local d = ring()
  local battery = instanceItem("Base.Battery")
  local bag = instanceItem("Base.Bag_Schoolbag"):getInventory()
  bag:AddItem(battery)
  try("move.refused", function() local r = d:AddItem(battery) return ty(r) .. " ring=" .. n(d) .. " bag=" .. n(bag) .. " in_bag=" .. B(battery:getContainer() == bag) end)
  -- hasRoomFor and isItemAllowed with a character
  local e = ring()
  E("room.ring", {battery = B(call(e, "hasRoomFor", bot, instanceItem("Base.Battery"))), key = B(call(e, "hasRoomFor", bot, instanceItem("Base.Key1"))),
    battery_allowed = B(call(e, "isItemAllowed", instanceItem("Base.Battery"))), key_allowed = B(call(e, "isItemAllowed", instanceItem("Base.Key1")))})
  -- a free-standing container given the function by name
  local f = ItemContainer.new()
  E("free.fresh", {fn = tostring(call(f, "getAcceptItemFunction")), cat = tostring(call(f, "getOnlyAcceptCategory")), battery = B(f:isItemAllowed(instanceItem("Base.Battery")))})
  try("free.setfn", function() f:setAcceptItemFunction("AcceptItemFunction.KeyRing") return tostring(call(f, "getAcceptItemFunction")) end)
  E("free.afterset", {battery = B(call(f, "isItemAllowed", instanceItem("Base.Battery"))), key = B(call(f, "isItemAllowed", instanceItem("Base.Key1")))})
  try("free.addrefused", function() local r = f:AddItem(instanceItem("Base.Battery")) return ty(r) .. " n=" .. n(f) end)
  local g = ItemContainer.new()
  try("free.setcat", function() g:setOnlyAcceptCategory("Key") return tostring(call(g, "getOnlyAcceptCategory")) end)
  E("free.aftercat", {battery = B(call(g, "isItemAllowed", instanceItem("Base.Battery"))), key = B(call(g, "isItemAllowed", instanceItem("Base.Key1")))})
  try("free.addcat", function() local r = g:AddItem(instanceItem("Base.Battery")) return ty(r) .. " n=" .. n(g) end)
end)

-- 3. the top-level lists of the item distributions that a spawned container item would be filled from
sect(function()
  local row = {}
  for _, holder in ipairs(HOLDERS) do
    local short = holder:gsub("^Base%.", "")
    local ok, has = pcall(function() return SuburbsDistributions[short] ~= nil end)
    row[short] = ok and B(has) or "err"
  end
  row.tag = "acc.distribution"
  ctx.emit(row)
end)

-- 4. what the top-level lists of the holders that have one say (the lists a spawned container item is filled from)
sect(function()
  local function listing(t)
    if type(t) ~= "table" then return "none" end
    local parts = {}
    for i = 1, #t, 2 do parts[#parts + 1] = tostring(t[i]) .. ":" .. tostring(t[i + 1]) end
    return table.concat(parts, ",")
  end
  for _, holder in ipairs(HOLDERS) do
    local short = holder:gsub("^Base%.", "")
    local ok, top = pcall(function() return SuburbsDistributions[short] end)
    if ok and type(top) == "table" then
      local junk = top.junk
      E("acc.list", {holder = short, rolls = tostring(top.rolls), fillrand = tostring(top.fillRand), items = listing(top.items), junkrolls = junk and tostring(junk.rolls) or "none",
        junk = junk and listing(junk.items) or "none", procedural = tostring(top.procedural)})
    end
  end
end)
