-- s9: traits against wound healing time (a scratch, a cut) and against effective container capacity
local ctx = ...
local gt = getGameTime()
local function setm(m) gt:setMultiplier(1.0) gt:setMultiplier(m / gt:getMultiplier()) end
local p0 = ctx.player()
local function newp() return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0) end
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
local TRAITS = { "none", "FAST_HEALER", "SLOW_HEALER", "RESILIENT", "PRONE_TO_ILLNESS", "THICK_SKINNED", "THIN_SKINNED", "ORGANIZED", "DISORGANIZED", "WEAK_STOMACH", "IRON_GUT" }
local function part_state(part)
  return string.format("scratch=%.4f cut=%.4f deep=%.4f bleed=%.4f health=%.4f pain=%.4f addpain=%.4f", part:getScratchTime(), part:getCutTime(), part:getDeepWoundTime(), part:getBleedingTime(), part:getHealth(), part:getPain(), part:getAdditionalPain())
end
for _, name in ipairs(TRAITS) do
  setm(4.5)
  local p = newp()
  if name ~= "none" then p:getCharacterTraits():add(CharacterTrait[name]) end
  local bd = p:getBodyDamage()
  local part = bd:getBodyPart(BodyPartType.Hand_L)
  local ok1, e1 = pcall(function() part:setScratched(true, false) end)
  local ok2, e2 = pcall(function() part:setCut(true) end)
  local row = { "start " .. part_state(part) .. " setScratched=" .. tostring(ok1) .. " setCut=" .. tostring(ok2) }
  for k = 1, 3 do
    for _ = 1, 200 do p:update() end
    row[#row + 1] = "after " .. (k * 200) .. " " .. part_state(part)
  end
  ctx.emit({label = "heal " .. name, v = table.concat(row, " || ")})
end
for _, name in ipairs(TRAITS) do
  local p = newp()
  if name ~= "none" then p:getCharacterTraits():add(CharacterTrait[name]) end
  local bag = instanceItem("Base.Bag_Schoolbag")
  p:getInventory():AddItem(bag)
  local c = bag:getInventory()
  local r = {}
  for _, fn in ipairs({ "getCapacity", "getEffectiveCapacity", "getMaxWeight", "getWeightReduction" }) do
    local ok, v = pcall(function() if fn == "getEffectiveCapacity" then return c[fn](c, p) end return c[fn](c) end)
    r[#r + 1] = fn .. "=" .. (ok and tostring(v) or "err")
  end
  local inv = p:getInventory()
  local ok, v = pcall(function() return inv:getEffectiveCapacity(p) end)
  r[#r + 1] = "playerInvEffective=" .. (ok and tostring(v) or "err")
  ctx.emit({label = "capacity " .. name, v = table.concat(r, " ")})
end
ctx.emit({kind = "end"})
