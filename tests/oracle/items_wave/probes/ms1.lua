-- ms1: hotbar weight (attached slot, the tag that lightens attached items), food custom weight and eating with it.
local sqf = freeSquare(true)
local function newp() return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), sqf:getX() + 0.5, sqf:getY() + 0.5, 0) end
local function try2(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind="try", label=label, ok=ok, v=(type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok and v
end
local p = newp()
local inv = p:getInventory()
local function cw() return inv:getCapacityWeight() end
for _, full in ipairs({"Base.Hammer", "Base.Axe", "Base.Pan", "Base.HandTorch", "Base.Bag_Schoolbag"}) do
  inv:removeAllItems()
  local it = instanceItem(full)
  inv:AddItem(it)
  local row = {kind="hotbar", item=full, actual=it:getActualWeight(), unequipped=it:getUnequippedWeight(), equipped=it:getEquippedWeight(), hotbarw=it:getHotbarEquippedWeight()}
  row.cw_loose = cw()
  try2("attach", function() it:setAttachedSlot(1); it:setAttachedSlotType("Back") end)
  row.slot = try2("getslot", function() return it:getAttachedSlot() end)
  row.cw_attached = cw()
  row.invweight_attached = try2("invw", function() return p:getInventoryWeight() end)
  p:setPrimaryHandItem(it)
  row.cw_attached_and_held = cw()
  p:setPrimaryHandItem(nil)
  try2("detach", function() it:setAttachedSlot(-1) end)
  row.cw_detached = cw()
  -- the tag
  local tagged = try2("addtag", function() local tags = it:getTags(); tags:add(ItemTag.LIGHT_WHEN_ATTACHED); return tostring(it:hasTag(ItemTag.LIGHT_WHEN_ATTACHED)) end)
  row.tagged = tagged
  row.hotbarw_tag = it:getHotbarEquippedWeight()
  try2("attach2", function() it:setAttachedSlot(1) end)
  row.cw_attached_tag = cw()
  try2("detach", function() it:setAttachedSlot(-1) end)
  ctx.emit(row)
end
-- food custom weight
local f = instanceItem("Base.Apple")
local seq = {}
local function snap(tag) seq[#seq + 1] = {tag, f:getActualWeight(), f:getWeight(), f:getHungChange()} end
snap("new")
f:setActualWeight(2.0); snap("setActual2")
try2("isCustom0", function() return f:isCustomWeight() end)
f:setCustomWeight(true); snap("custom_on")
f:setHungChange(f:getHungChange() / 2); snap("hung_half_custom")
f:setActualWeight(1.0); snap("setActual1_custom")
f:setCustomWeight(false); snap("custom_off")
ctx.emit({kind="foodweight_seq", seq=seq})
for _, frac in ipairs({0.5, 1.0}) do
  local g = instanceItem("Base.Apple"); inv:AddItem(g)
  g:setActualWeight(2.0); g:setCustomWeight(true)
  local before = {g:getActualWeight(), g:getHungChange()}
  p:Eat(g, frac, false)
  local ok, w = pcall(function() return g:getActualWeight() end)
  local ok2, h = pcall(function() return g:getHungChange() end)
  ctx.emit({kind="custom_eat", frac=frac, before=before, w=ok and w or "err", h=ok2 and h or "err", inInv=inv:contains(g)})
end
-- item with ReplaceOnUse and custom weight
local r = instanceItem("Base.RemouladeFull")
local rs = {}
rs[#rs + 1] = {"new", r:getActualWeight(), r:getWeight()}
r:setActualWeight(3.0); r:setCustomWeight(true)
rs[#rs + 1] = {"custom3", r:getActualWeight(), r:getWeight()}
ctx.emit({kind="custom_replace", seq=rs})
ctx.emit({kind="ms1_done"})
