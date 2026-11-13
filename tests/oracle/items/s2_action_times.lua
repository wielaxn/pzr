-- S2 probe 1: the time and the flags of the first-slice timed actions, built with the shipped constructors (spec/sim/timed-actions.md TA30 to TA52).
-- Server script; receives ctx; one JSON line per observation. Script-made players (IsoPlayer.new) beside the bot. Nothing is queued or updated here.
-- Each row gives the constructor's values (maxTime and the stop flags as the Lua sets them) and, after the shipped create step, the scaled maxTime and the
-- integer the engine keeps (a.action:getTime()). A constructor that errors on the server is recorded, not fought.
local ctx = ...
local bot = ctx.player()
local function B(b) return b and "t" or "f" end
local function E(tag, t) t = t or {} t.tag = tag ctx.emit(t) end
local function sect(name, fn) local ok, err = pcall(fn) if not ok then E("section_error", {section = name, err = tostring(err):sub(1, 160)}) end end
local function fresh(dx) return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + (dx or 3), bot:getY(), 0) end
local function item(name, w) local ok, it = pcall(instanceItem, name) if ok and it then if w then it:setActualWeight(w) end return it end end

-- the client-only globals the shipped files touch at load or in a constructor: stubbed, and said so in the output
local stubs = {}
if not ISInventoryPage then ISInventoryPage = {} stubs[#stubs + 1] = "ISInventoryPage" end
if not getPlayerInventory then getPlayerInventory = function() return {refreshBackpacks = function() end} end stubs[#stubs + 1] = "getPlayerInventory" end
if not getPlayerHotbar then getPlayerHotbar = function() return {isItemAttached = function() return false end, reloadIcons = function() end, attachedItems = {}} end stubs[#stubs + 1] = "getPlayerHotbar" end
local function safe(f) local ok, v = pcall(f) if ok then return v end return "err" end
local loaded = {}
for _, f in ipairs({"ISBaseTimedAction", "ISTimedActionQueue", "ISTransferAction", "ISInventoryTransferAction", "ISWearClothing", "ISEquipWeaponAction", "ISUnequipAction",
  "ISDropWorldItemAction", "ISGrabItemAction", "ISEatFoodAction", "ISDrinkFluidAction", "ISTakePillAction", "ISReadABook", "ISOpenContainerTimedAction",
  "ISAttachItemHotbar", "ISDetachItemHotbar", "ISConsolidateDrainable"}) do
  local ok, err = pcall(require, "TimedActions/" .. f)
  loaded[#loaded + 1] = f .. "=" .. B(ok) .. (ok and "" or ":" .. tostring(err):sub(1, 50))
end
E("env", {stubs = table.concat(stubs, ","), isServer = B(isServer()), isClient = B(isClient()), loaded = table.concat(loaded, " ")})

-- one row: build, then create (scale and the engine object)
local function row(tag, make, extra)
  local ok, a = pcall(make)
  if not ok or type(a) ~= "table" then E(tag, {err = tostring(a):sub(1, 140)}) return end
  local r = {maxTime0 = a.maxTime, walk = B(a.stopOnWalk), run = B(a.stopOnRun), aim = B(a.stopOnAim), loop = B(a.loopedAction), bar = B(a.useProgressBar),
    cal = a.caloriesModifier, hands = B(a.ignoreHandsWounds), fromHotbar = B(a.fromHotbar), animSpeed = a.animSpeed}
  if extra then for k, v in pairs(extra) do r[k] = v end end
  local ok2, err = pcall(function() a:create() end)
  if ok2 then r.maxTime1 = a.maxTime r.engineInt = a.action:getTime() else r.create_err = tostring(err):sub(1, 100) end
  E(tag, r)
end

sect("env", function()
  local p = fresh(3)
  E("char", {instant = B(p:isTimedActionInstant()), modifier = p:getTimedActionTimeModifier(), mpd = getGameTime():getMinutesPerDay(), speed = getGameTime():getMultiplier(),
    minutesPerPage = getSandboxOptions():getOptionByName("MinutesPerPage"):getValue()})
end)

-- transfer: weight by route (the shipped constructor; the move itself is s1_transfer.lua)
sect("transfer", function()
  local p = fresh(4)
  local inv = p:getInventory()
  local bag = item("Base.Bag_Schoolbag") inv:AddItem(bag)
  local bin = bag:getInventory()
  local floor, crate = ItemContainer.new("floor", nil, nil), ItemContainer.new("crate", nil, nil)
  local routes = {{"inv_bag", inv, bin}, {"inv_crate", inv, crate}, {"crate_inv", crate, inv}, {"bag_inv", bin, inv}, {"inv_floor", inv, floor}, {"crate_floor", crate, floor},
    {"floor_inv", floor, inv}, {"bag_floor", bin, floor}, {"crate_bag", crate, bin}}
  for _, w in ipairs({0.1, 0.5, 1, 3, 10}) do
    for _, r in ipairs(routes) do
      local it = item("Base.Nails", w)
      row("transfer." .. r[1], function() return ISInventoryTransferAction:new(p, it, r[2], r[3]) end, {w = w, aw = safe(function() return it:getActualWeight() end)})
    end
  end
  local worn = item("Base.Bag_Schoolbag") inv:AddItem(worn)
  local okw = pcall(function() p:setWornItem(worn:canBeEquipped(), worn) end)
  local it = item("Base.Nails", 1)
  row("transfer.inv_wornbag", function() return ISInventoryTransferAction:new(p, it, inv, worn:getInventory()) end, {w = 1, worn_ok = B(okw)})
end)

-- traits and moods on one transfer (inv to bag, weight 1) and one wear
sect("modifiers", function()
  for _, trait in ipairs({"DEXTROUS", "ALL_THUMBS"}) do
    local p = fresh(5)
    local added = pcall(function() p:getCharacterTraits():add(CharacterTrait[trait]) end)
    local bag = item("Base.Bag_Schoolbag") p:getInventory():AddItem(bag)
    local it = item("Base.Nails", 1)
    row("mod.trait." .. trait, function() return ISInventoryTransferAction:new(p, it, p:getInventory(), bag:getInventory()) end, {added = B(added), has = B(p:hasTrait(CharacterTrait[trait]))})
  end
  for _, u in ipairs({0, 20, 50, 70, 90}) do
    local p = fresh(6)
    p:getStats():set(CharacterStat.UNHAPPINESS, u) p:update() p:update()
    local shirt = item("Base.Tshirt_DefaultTEXTURE_TINT") p:getInventory():AddItem(shirt)
    row("mod.unhappy", function() return ISWearClothing:new(p, shirt) end, {unhappiness = u, level = p:getMoodles():getMoodleLevel(MoodleType.UNHAPPY)})
  end
end)

-- equip, unequip, wear: the times the interface gives, the stop flags by body location
sect("equip", function()
  local p = fresh(7)
  local hammer, axe = item("Base.Hammer"), item("Base.Axe")
  for _, it in ipairs({hammer, axe}) do p:getInventory():AddItem(it) end
  for _, t in ipairs({1, 20, 50}) do
    row("equip.primary", function() return ISEquipWeaponAction:new(p, hammer, t, true, false) end, {t = t})
    row("equip.secondary", function() return ISEquipWeaponAction:new(p, hammer, t, false, false) end, {t = t})
  end
  row("equip.two_hand_axe", function() return ISEquipWeaponAction:new(p, axe, 50, true, true) end, {})
  row("equip.one_hand_flag_on_axe", function() return ISEquipWeaponAction:new(p, axe, 50, true, false) end, {})
  row("unequip.hand", function() return ISUnequipAction:new(p, hammer, 50) end, {})
  row("unequip.drop", function() return ISUnequipAction:new(p, hammer, 1, "drop") end, {})
end)
sect("wear", function()
  local p = fresh(8)
  for _, n in ipairs({"Base.Tshirt_DefaultTEXTURE_TINT", "Base.Hat_Fedora", "Base.Shoes_Black", "Base.Trousers_DefaultTEXTURE_TINT", "Base.Glasses_Normal", "Base.Gloves_LeatherGloves",
    "Base.Jacket_Black", "Base.Socks_Ankle", "Base.Bag_Schoolbag", "Base.Scarf_White", "Base.Belt2"}) do
    local it = item(n)
    if it then
      p:getInventory():AddItem(it)
      local loc = tostring(it:getBodyLocation() or "") .. "|" .. tostring(it:canBeEquipped() or "")
      row("wear." .. n, function() return ISWearClothing:new(p, it) end, {loc = loc})
      row("takeoff." .. n, function() return ISUnequipAction:new(p, it, 50) end, {loc = loc})
    else E("wear." .. n, {err = "no item"}) end
  end
end)

-- drop to the floor, pick up from the floor, open a container, hotbar, consolidate
sect("floor", function()
  local p = fresh(9)
  local sq = getCell():getGridSquare(math.floor(p:getX()), math.floor(p:getY()), 0)
  for _, w in ipairs({0.1, 0.5, 1, 3, 10}) do
    local it = item("Base.Nails", w) p:getInventory():AddItem(it)
    row("drop", function() return ISDropWorldItemAction:new(p, it, sq, 0.5, 0.5, 0, 0, false) end, {w = w, aw = safe(function() return it:getActualWeight() end)})
    local g = item("Base.Nails", w)
    local wi = sq:AddWorldInventoryItem(g, 0.5, 0.5, 0)
    row("grab", function() return ISGrabItemAction:new(p, wi:getWorldItem(), 30) end, {w = w})
    pcall(function() sq:removeWorldObject(wi:getWorldItem()) end)
  end
  row("open_container", function() return ISOpenContainerTimedAction:new(p, ItemContainer.new("crate", nil, nil), 30, 0, 0) end, {})
  local a, b = item("Base.Pills"), item("Base.Pills")
  p:getInventory():AddItem(a) p:getInventory():AddItem(b)
  row("consolidate", function() return ISConsolidateDrainable:new(p, a, b, nil) end, {})
  row("hotbar.attach", function() return ISAttachItemHotbar:new(p, a, "Belt Left", 1, {name = "Belt", type = "BeltLeft"}) end, {})
  row("hotbar.detach", function() return ISDetachItemHotbar:new(p, a) end, {})
end)

-- eat, drink, pill, read
sect("consume", function()
  local p = fresh(10)
  for _, n in ipairs({"Base.Apple", "Base.TinnedBeans", "Base.Pop", "Base.Cigarettes", "Base.Bread", "Base.Chocolate"}) do
    local it = item(n)
    if it then
      p:getInventory():AddItem(it)
      for _, pct in ipairs({1, 0.5, 0.25}) do row("eat." .. n, function() return ISEatFoodAction:new(p, it, pct) end, {pct = pct, eatTime = safe(function() return it:getEatTime() end), hunger = safe(function() return it:getBaseHunger() end)}) end
    else E("eat." .. n, {err = "no item"}) end
  end
  local bottle = item("Base.WaterBottle")
  if bottle then
    p:getInventory():AddItem(bottle)
    pcall(function() local fc = bottle:getFluidContainer() fc:addFluid(Fluid.Water, fc:getCapacity()) end)
    row("drink", function() return ISDrinkFluidAction:new(p, bottle, 1) end, {fc = safe(function() return B(bottle:getFluidContainer() ~= nil) end)})
  end
  local pills = item("Base.Pills") p:getInventory():AddItem(pills)
  row("pill", function() return ISTakePillAction:new(p, pills) end, {})
  for _, n in ipairs({"Base.BookCarpentry1", "Base.ComicBook", "Base.Magazine", "Base.Newspaper"}) do
    for _, trait in ipairs({"none", "FAST_READER", "SLOW_READER"}) do
      local q = fresh(11)
      local it = item(n)
      if it then
        q:getInventory():AddItem(it)
        local okt = trait == "none" or pcall(function() q:getCharacterTraits():add(CharacterTrait[trait]) end)
        row("read." .. n, function() return ISReadABook:new(q, it) end, {trait = trait, ok = B(okt), pages = safe(function() return it:getNumberOfPages() end)})
      end
    end
  end
end)
