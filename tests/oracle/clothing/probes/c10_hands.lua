-- c10: equipped-item slots: the two hands, two-handed weapons, a worn item that is also held, items attached to the body
local _ok, _err = pcall(function()
local p = newp(3)
local function hands()
  local a, b = p:getPrimaryHandItem(), p:getSecondaryHandItem()
  return (a and a:getFullType() or "-") .. "|" .. (b and b:getFullType() or "-")
end
local function mk(full) local it = instanceItem(full) p:getInventory():AddItem(it) return it end
local axe, bat, knife, bag, jacket, hat = mk("Base.Axe"), mk("Base.BaseballBat"), mk("Base.KitchenKnife"), mk("Base.Bag_Schoolbag"), mk("Base.Jacket_Padded"), mk("Base.Hat_WinterHat")
ctx.emit({kind = "two", axe = tostring(axe:isTwoHandWeapon()), bat = tostring(bat:isTwoHandWeapon()), knife = tostring(knife:isTwoHandWeapon()), axe_req = tostring(axe:isRequiresEquippedBothHands())})
local steps = {
  {"axe primary", function() p:setPrimaryHandItem(axe) end},
  {"knife secondary", function() p:setSecondaryHandItem(knife) end},
  {"axe secondary", function() p:setSecondaryHandItem(axe) end},
  {"knife primary", function() p:setPrimaryHandItem(knife) end},
  {"bat primary", function() p:setPrimaryHandItem(bat) end},
  {"bat primary, secondary knife", function() p:setSecondaryHandItem(knife) end},
  {"clear secondary", function() p:setSecondaryHandItem(nil) end},
  {"bat secondary", function() p:setSecondaryHandItem(bat) end},
  {"clear both", function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end},
  {"bag primary", function() p:setPrimaryHandItem(bag) end},
  {"wear bag back", function() p:setClothingItem_Back(bag) end},
  {"wear jacket", function() p:setWornItem(jacket:getBodyLocation(), jacket) end},
  {"jacket primary (worn)", function() p:setPrimaryHandItem(jacket) end},
  {"unwear jacket", function() p:removeWornItem(jacket) end},
  {"jacket primary (unworn)", function() p:setPrimaryHandItem(jacket) end},
  {"wear jacket while held", function() p:setWornItem(jacket:getBodyLocation(), jacket) end},
  {"clear both 2", function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end},
}
for _, s in ipairs(steps) do
  local ok, err = pcall(s[2])
  local wi = p:getWornItems()
  local w = {}
  for i = 0, wi:size() - 1 do w[#w + 1] = tostring(wi:getItemByIndex(i):getBodyLocation()) end
  ctx.emit({kind = "hands", step = s[1], ok = ok, err = ok and "" or tostring(err), hands = hands(), worn = table.concat(w, ","), jacket_worn = tostring(p:isEquippedClothing(jacket)),
    axe_eq = tostring(axe:isEquipped()), bat_in_both = tostring(p:isItemInBothHands(bat))})
end
-- a worn item moved out of the inventory
p:clearWornItems()
local j2 = mk("Base.Jacket_Padded")
p:setWornItem(j2:getBodyLocation(), j2)
p:getInventory():Remove(j2)
ctx.emit({kind = "removed_inventory", worn = p:getWornItems():size(), worn_flag = tostring(p:isEquippedClothing(j2))})
-- the same item twice
p:clearWornItems()
local j3, j4 = mk("Base.Jacket_Padded"), mk("Base.Jacket_Padded")
p:setWornItem(j3:getBodyLocation(), j3); p:setWornItem(j4:getBodyLocation(), j4)
ctx.emit({kind = "twice", worn = p:getWornItems():size(), first = tostring(p:isEquippedClothing(j3)), second = tostring(p:isEquippedClothing(j4))})
-- the exact slots of the body location group, ordering of the worn list
p:clearWornItems()
for _, f in ipairs({"Base.Shoes_Black", "Base.Tshirt_Sport", "Base.Trousers_Denim", "Base.Hat_WinterHat", "Base.Jacket_Padded"}) do wear(p, f) end
local wi, t = p:getWornItems(), {}
for i = 0, wi:size() - 1 do t[#t + 1] = tostring(wi:getItemByIndex(i):getBodyLocation()) .. "=" .. wi:getItemByIndex(i):getFullType() end
ctx.emit({kind = "order", worn = table.concat(t, " ")})
ctx.emit({kind = "done"})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c10", err = tostring(_err)}) end
