-- Hands, heavy items and drops of a script-made player on the server (spec/sim/player-inventory.md N1 to N9).
local ctx = ...
local bot = ctx.player()
local log = {}
local function evt(name) return function(...) local t = {}; for _, v in ipairs({...}) do t[#t + 1] = tostring(v) end; log[#log + 1] = name .. "(" .. table.concat(t, ",") .. ")" end end
for _, n in ipairs({"OnEquipPrimary", "OnEquipSecondary", "onItemFall", "OnContainerUpdate"}) do if Events[n] then Events[n].Add(evt(n)) end end
local function fresh(dx) return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + (dx or 3), bot:getY(), 0) end
local function floor_items(p)
  local sq = getCell():getGridSquare(math.floor(p:getX()), math.floor(p:getY()), 0)
  local out = {}
  if sq then local w = sq:getWorldObjects(); for i = 0, w:size() - 1 do out[#out + 1] = w:get(i):getItem():getFullType() end end
  return table.concat(out, ",")
end
local function try(tag, fn) log = {}; local ok, v = pcall(fn); ctx.emit({tag = tag, ok = ok, v = tostring(v), events = table.concat(log, " | ")}) end

local p = fresh(3)
local bat, axe, bag = instanceItem("Base.BaseballBat"), instanceItem("Base.Axe"), instanceItem("Base.Bag_ALICEpack")
for _, it in ipairs({bat, axe, bag}) do p:getInventory():AddItem(it) end
try("set primary bat", function() p:setPrimaryHandItem(bat) return tostring(p:getPrimaryHandItem()) end)
try("set primary bat again", function() p:setPrimaryHandItem(bat) return "again" end)
try("set secondary bat (both)", function() p:setSecondaryHandItem(bat) return tostring(p:isItemInBothHands(bat)) end)
try("set secondary axe", function() p:setSecondaryHandItem(axe) return tostring(p:isItemInBothHands(bat)) .. tostring(p:isHandItem(axe)) end)
try("not in inventory", function() local x = instanceItem("Base.Hammer"); p:setPrimaryHandItem(x) return tostring(p:getInventory():contains(x)) end)
try("weapon variable", function() p:setPrimaryHandItem(bat) return tostring(p:getVariableString("Weapon")) end)
try("clear primary", function() p:setPrimaryHandItem(nil) return tostring(p:getVariableString("Weapon")) end)
try("hand-to-hand with bag in hand", function() p:setPrimaryHandItem(bag) p:setSecondaryHandItem(nil) return tostring(p:canPerformHandToHandCombat()) end)
try("heavy bag", function() return tostring(InventoryItem.isHeavyItem(bag)) .. tostring(InventoryItem.isHeavyItem(bat)) end)
try("dropHeavyItems with bag in hand", function() local before = floor_items(p); p:dropHeavyItems(); return before .. " -> " .. floor_items(p) .. " primary=" .. tostring(p:getPrimaryHandItem()) .. " bag in inv=" .. tostring(p:getInventory():contains(bag)) end)
-- drop hand items with a weapon in both hands
local q = fresh(5)
local bat2 = instanceItem("Base.BaseballBat"); q:getInventory():AddItem(bat2); q:setPrimaryHandItem(bat2); q:setSecondaryHandItem(bat2)
try("dropHandItems both", function() local before = floor_items(q); q:dropHandItems(); return before .. " -> " .. floor_items(q) .. " p=" .. tostring(q:getPrimaryHandItem()) .. " s=" .. tostring(q:getSecondaryHandItem()) .. " inInv=" .. tostring(q:getInventory():contains(bat2)) end)
-- worn replacement
local r = fresh(7)
local s1, s2 = instanceItem("Base.Shoes_Black"), instanceItem("Base.Shoes_ArmyBoots")
r:getInventory():AddItem(s1); r:getInventory():AddItem(s2)
try("wear shoes", function() r:setWornItem(s1:getBodyLocation(), s1) return r:getWornItems():size() end)
try("wear boots over shoes", function() r:setWornItem(s2:getBodyLocation(), s2) return tostring(r:getWornItem(s1:getBodyLocation())) .. " worn=" .. r:getWornItems():size() .. " s1inInv=" .. tostring(r:getInventory():contains(s1)) end)
-- hand-to-hand eligibility
for _, name in ipairs({"Base.Bag_ALICEpack", "Base.Generator", "Base.Hammer", "Base.Axe", "Base.WaterBottle", "Base.Torch", "Base.Plank", "Base.Log", "Base.Sledgehammer"}) do
  local it = instanceItem(name)
  if it then
    local u = fresh(9); u:getInventory():AddItem(it); u:setPrimaryHandItem(it)
    ctx.emit({tag = "eligibility", item = name, heavy = InventoryItem.isHeavyItem(it), canHandToHand = u:canPerformHandToHandCombat(), isWeapon = it:IsWeapon()})
  else ctx.emit({tag = "noitem", name = name}) end
end
-- corpse item weight and fit
local c = fresh(11)
try("corpse item", function()
  local ok, item = pcall(function() return c:becomeCorpseItem(c:getInventory(), c) end)
  return tostring(ok) .. " " .. tostring(item) .. " weight=" .. tostring(IsoGameCharacter.getWeightAsCorpse and IsoGameCharacter.getWeightAsCorpse() or "n/a")
end)
