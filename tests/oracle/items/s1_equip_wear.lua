-- S1 probe 3: hands, worn items, attached items and the events they fire, as a script sees them (extends tests/oracle/player/inventory_slots.lua).
-- Server script; receives ctx; one JSON line per observation. Script-made players (IsoPlayer.new) beside the bot.
local ctx = ...
local bot = ctx.player()
local function E(tag, t) t = t or {} t.tag = tag ctx.emit(t) end
local function B(b) return b and "t" or "f" end
local function ty(x) if x == nil then return "nil" end local ok, v = pcall(function() return x:getFullType() end) if ok and v then return v end return tostring(x) end
local function sect(fn) local ok, err = pcall(fn) if not ok then ctx.emit({tag = "section_error", err = tostring(err):sub(1, 120)}) end end
local function fresh(dx) return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + (dx or 3), bot:getY(), 0) end
local log = {}
local function note(name) return function(...) local t = {} for _, v in ipairs({...}) do t[#t + 1] = type(v) == "userdata" and ty(v) or tostring(v) end log[#log + 1] = name .. "(" .. table.concat(t, ",") .. ")" end end
for _, n in ipairs({"OnEquipPrimary", "OnEquipSecondary", "OnClothingUpdated", "onItemFall", "OnContainerUpdate"}) do if Events[n] then Events[n].Add(note(n)) end end
local function step(tag, fn) log = {} local ok, v = pcall(fn) E(tag, {ok = B(ok), v = tostring(v), events = table.concat(log, " | ")}) end
local function worn(p) local t = {} local w = p:getWornItems() for i = 0, w:size() - 1 do t[#t + 1] = tostring(w:get(i):getLocation()) .. "=" .. ty(w:get(i):getItem()) end return table.concat(t, ",") end

-- 1. hands: the links an item keeps to the character that holds it
sect(function()
  local p = fresh(3)
  local bat, knife = instanceItem("Base.BaseballBat"), instanceItem("Base.KitchenKnife")
  p:getInventory():AddItem(bat) p:getInventory():AddItem(knife)
  E("hand.before", {equipparent = tostring(bat:getEquipParent()), isequipped = B(p:isEquipped(bat)), primary = ty(p:getPrimaryHandItem())})
  step("hand.set_primary", function() p:setPrimaryHandItem(bat) return "equipparent_is_p=" .. B(bat:getEquipParent() == p) .. " isequipped=" .. B(p:isEquipped(bat)) .. " variable=" .. tostring(p:getVariableString("Weapon")) end)
  step("hand.set_secondary_other", function() p:setSecondaryHandItem(knife) return "knife_parent=" .. B(knife:getEquipParent() == p) end)
  step("hand.swap_primary_to_knife", function() p:setPrimaryHandItem(knife) return "bat_parent=" .. tostring(bat:getEquipParent()) .. " knife_parent=" .. B(knife:getEquipParent() == p) .. " secondary=" .. ty(p:getSecondaryHandItem()) end)
  step("hand.remove_from_hands", function() local r = p:removeFromHands(knife) return "ret=" .. tostring(r) .. " primary=" .. ty(p:getPrimaryHandItem()) .. " secondary=" .. ty(p:getSecondaryHandItem()) .. " parent=" .. tostring(knife:getEquipParent()) end)
  step("hand.remove_from_hands_notheld", function() local r = p:removeFromHands(bat) return "ret=" .. tostring(r) end)
  step("hand.clear_primary_variable", function() p:setPrimaryHandItem(nil) return tostring(p:getVariableString("Weapon")) end)
  step("hand.is_equipped_after_clear", function() return B(p:isEquipped(bat)) .. B(p:isHandItem(bat)) end)
end)

-- 2. two-handed weapons: what the engine does with the other hand (the shipped equip action does the rest)
sect(function()
  local p = fresh(4)
  local axe, knife = instanceItem("Base.Axe"), instanceItem("Base.KitchenKnife")
  p:getInventory():AddItem(axe) p:getInventory():AddItem(knife)
  E("two.flags", {axe_two = tostring(axe:isTwoHandWeapon()), axe_require_both = tostring(axe.isRequiresEquippedBothHands and axe:isRequiresEquippedBothHands()), knife_two = tostring(knife:isTwoHandWeapon())})
  step("two.set_primary_axe_with_secondary_knife", function() p:setSecondaryHandItem(knife) p:setPrimaryHandItem(axe) return "secondary=" .. ty(p:getSecondaryHandItem()) end)
end)

-- 3. worn items: list order, location lookup, removal, what a removal leaves behind
sect(function()
  local p = fresh(5)
  local shoes, shirt, hat = instanceItem("Base.Shoes_Black"), instanceItem("Base.Tshirt_DefaultTEXTURE_TINT"), instanceItem("Base.Hat_Fedora")
  for _, it in ipairs({shoes, shirt, hat}) do p:getInventory():AddItem(it) end
  E("worn.before", {size = p:getWornItems():size(), loc = tostring(shoes:getBodyLocation()), shirt_loc = tostring(shirt:getBodyLocation()), hat_loc = tostring(hat:getBodyLocation())})
  step("worn.wear_shoes", function() p:setWornItem(shoes:getBodyLocation(), shoes) return worn(p) .. " iswornflag=" .. B(shoes:isWorn()) .. " equipped=" .. B(p:isEquipped(shoes)) .. " equippedclothing=" .. B(p:isEquippedClothing(shoes)) end)
  step("worn.wear_shirt", function() p:setWornItem(shirt:getBodyLocation(), shirt) return worn(p) end)
  step("worn.wear_hat", function() p:setWornItem(hat:getBodyLocation(), hat) return worn(p) end)
  step("worn.lookup", function() return ty(p:getWornItem(shirt:getBodyLocation())) .. " | " .. ty(p:getWornItems():getItem(hat:getBodyLocation())) .. " | idx0=" .. tostring(p:getWornItems():get(0):getLocation()) end)
  step("worn.remove_hat", function() p:removeWornItem(hat) return worn(p) .. " inInv=" .. B(p:getInventory():contains(hat)) .. " iswornflag=" .. B(hat:isWorn()) end)
  step("worn.remove_hat_again", function() p:removeWornItem(hat) return worn(p) end)
  step("worn.remove_nofire", function() p:removeWornItem(shirt, false) return worn(p) end)
  step("worn.wear_by_constant", function() p:setWornItem(ItemBodyLocation.HAT, hat) return worn(p) .. " same=" .. B(ItemBodyLocation.HAT == hat:getBodyLocation()) end)
  step("worn.wear_string_location", function() p:setWornItem("base:hat", hat) return worn(p) end)
  step("worn.clear", function() p:clearWornItems() return worn(p) .. " size=" .. p:getWornItems():size() end)
  step("worn.getbodylocationgroup", function() local grp = p:getBodyLocationGroup() return tostring(grp ~= nil) end)
end)

-- 4. wearing something the inventory has no room for, and taking a worn item out of the inventory
sect(function()
  local p = fresh(6)
  local inv = p:getInventory()
  local boots = instanceItem("Base.Shoes_ArmyBoots")
  local shoes = instanceItem("Base.Shoes_Black")
  inv:AddItem(shoes) p:setWornItem(shoes:getBodyLocation(), shoes)
  local filler = instanceItem("Base.Nails") filler:setActualWeight(60) inv:AddItem(filler)
  E("worn.full", {capacity_weight = inv:getCapacityWeight(), full = B(inv:isFull(p))})
  step("worn.replace_when_full", function() p:setWornItem(boots:getBodyLocation(), boots) local sq = p:getCurrentSquare() local n = sq and sq:getWorldObjects():size() or -1 return worn(p) .. " shoes_in_inv=" .. B(inv:contains(shoes)) .. " floor=" .. n end)
end)

-- 5. attached items (the hotbar): what the engine stores
sect(function()
  local p = fresh(7)
  local axe = instanceItem("Base.Axe") p:getInventory():AddItem(axe)
  step("attach.init_group", function() p:initAttachedItems("Human") return "size=" .. tostring(p:getAttachedItems():size()) end)
  step("attach.fresh", function() return "size=" .. tostring(p:getAttachedItems():size()) end)
  step("attach.get_empty", function() return ty(p:getAttachedItem("Axe Back")) end)
  step("attach.set", function() axe:setAttachedSlot(1) axe:setAttachedSlotType("Back") axe:setAttachedToModel("axe_back") p:setAttachedItem("Axe Back", axe) return "get=" .. ty(p:getAttachedItem("Axe Back")) .. " size=" .. p:getAttachedItems():size() .. " slot=" .. axe:getAttachedSlot() .. " type=" .. tostring(axe:getAttachedSlotType()) .. " model=" .. tostring(axe:getAttachedToModel()) .. " inInv=" .. B(p:getInventory():contains(axe)) end)
  step("attach.weight", function() return p:getInventory():getCapacityWeight() .. " vs " .. axe:getUnequippedWeight() end)
  step("attach.remove", function() p:removeAttachedItem(axe) return "get=" .. ty(p:getAttachedItem("Axe Back")) .. " slot=" .. axe:getAttachedSlot() end)
  step("attach.unknown_location", function() p:setAttachedItem("NoSuchSlot", axe) return "get=" .. ty(p:getAttachedItem("NoSuchSlot")) .. " size=" .. p:getAttachedItems():size() end)
end)

-- 6. dropping: the character's drop calls on a script-made player
sect(function()
  local p = fresh(8)
  local sq = getCell():getGridSquare(math.floor(p:getX()), math.floor(p:getY()), 0)
  local function floor() local t = {} local w = sq:getWorldObjects() for i = 0, w:size() - 1 do t[#t + 1] = ty(w:get(i):getItem()) end return table.concat(t, ",") end
  local bag = instanceItem("Base.Bag_ALICEpack") p:getInventory():AddItem(bag) p:setPrimaryHandItem(bag)
  step("drop.heavy", function() local before = floor() p:dropHeavyItems() return before .. " -> " .. floor() .. " hand=" .. ty(p:getPrimaryHandItem()) .. " inInv=" .. B(p:getInventory():contains(bag)) end)
  local bat = instanceItem("Base.BaseballBat") p:getInventory():AddItem(bat) p:setPrimaryHandItem(bat)
  step("drop.primary", function() local before = floor() p:dropPrimaryHandItem() return before .. " -> " .. floor() .. " hand=" .. ty(p:getPrimaryHandItem()) end)
end)
