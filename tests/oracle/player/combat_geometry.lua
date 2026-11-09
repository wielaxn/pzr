-- Melee target selection of the player: which zombies are in the hit list for a swing, by weapon, distance and angle, and which one comes first.
-- A script-made player faces east; a zombie is placed on a ring cell and the swing is started with pressedAttack; the hit list is read back.
-- Exploration first: every call is guarded and its result or error is printed once.
local ctx = ...
local bot = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
pcall(function() getSandboxOptions():getOptionByName("Zombies"):setValue(4) end)
local bx, by = math.floor(bot:getX() + 3) + 0.5, math.floor(bot:getY()) + 0.5
local P = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bx, by, 0)
local zombies = {}
local made_debug = 0
local function make_zombie(x, y)
  local zl = addZombiesInOutfit(x, y, 0, 1, "", 50, false, false, false, false, false, false, 1.0)
  if made_debug < 3 then made_debug = made_debug + 1; ctx.emit({tag = "make_debug", x = x, y = y, listnil = zl == nil, size = zl and zl:size() or -1, zombies_opt = tostring(getSandboxOptions():getOptionByName("Zombies"):getValue())}) end
  if zl == nil or zl:size() == 0 then
    local z = IsoZombie.new(getCell())
    z:setX(x); z:setY(y); z:setZ(0)
    local ok = pcall(function() z:setCurrent(getCell():getGridSquare(math.floor(x), math.floor(y), 0)) z:addToWorld() end)
    zombies[#zombies + 1] = z
    return z
  end
  local z = zl:get(0)
  pcall(function() z:setX(x) z:setY(y) z:setLastX(x) z:setLastY(y) z:setNextX(x) z:setNextY(y) end)
  pcall(function() z:setCurrent(getCell():getGridSquare(math.floor(x), math.floor(y), 0)) end)
  pcall(function() z:setUseless(true) z:setCanWalk(false) end)
  zombies[#zombies + 1] = z
  return z
end
local function clear_zombies()
  for _, z in ipairs(zombies) do pcall(function() z:removeFromWorld() z:removeFromSquare() end) end
  zombies = {}
end
local function face_east()
  local ok = pcall(function() P:setForwardDirection(1.0, 0.0) end)
  if not ok then pcall(function() P:setForwardDirection(Vector2.new(1.0, 0.0)) end) end
  pcall(function() P:setDir(IsoDirections.E) end)
end

-- discovery
try("weaponready", function() return tostring(P:isWeaponReady()) end)
try("canPerformHandToHandCombat", function() return tostring(P:canPerformHandToHandCombat()) end)
try("authorized", function() return tostring(P:isAuthorizedHandToHand()) .. tostring(P:isAuthorizedHandToHandAction()) end)
try("look vector", function() face_east(); local v = P:getLookVector(Vector2.new()) return v:getX() .. "," .. v:getY() end)
local bat = instanceItem("Base.BaseballBat")
P:getInventory():AddItem(bat); P:setPrimaryHandItem(bat); P:setSecondaryHandItem(bat)
try("weapon fields", function() return table.concat({bat:getMinRange(), bat:getMaxRange(), bat:getMinAngle(), bat:getMaxAngle(), tostring(pcall(function() return bat:getRangeMod(P) end))}, ",") end)

local function trial(tag, wname, dist, deg, extra)
  clear_zombies()
  face_east()
  local rad = math.rad(deg)
  local z = make_zombie(bx + dist * math.cos(rad), by + dist * math.sin(rad))
  local info = {tag = tag, weapon = wname, dist = dist, deg = deg, zx = z:getX() - bx, zy = z:getY() - by}
  pcall(function() P:clearHitInfo() end)
  pcall(function() P:setAttackStarted(false) P:setInitiateAttack(false) end)
  if extra then extra(P, z) end
  local ok, err = pcall(function() P:setIsAiming(true); pcall(function() P:setWeaponReady(true) end); pcall(function() P:setVariable('isAiming', true) end); P:pressedAttack() end)
  info.ready = tostring(pcall(function() return P:isWeaponReady() end)) .. '/' .. tostring(select(2, pcall(function() return P:isWeaponReady() end))); info.started = tostring(select(2, pcall(function() return P:isAttackStarted() end))); info.atype = tostring(select(2, pcall(function() return P:getAttackType() end)))
  info.ok = ok; info.err = ok and nil or tostring(err)
  local okl, list = pcall(function() return P:getHitInfoList() end)
  info.n = okl and list:size() or -1
  if okl and list:size() > 0 then
    local h = list:get(0)
    local hx = {}
    for _, m in ipairs({"getObject", "getDot", "getDistSq", "distSq", "dot"}) do
      local okm, v = pcall(function() return h[m](h) end)
      if okm then hx[#hx + 1] = m .. "=" .. tostring(v) end
    end
    info.first = table.concat(hx, " ")
  end
  ctx.emit(info)
  pcall(function() P:clearHitInfo() end)
  pcall(function() P:setAttackStarted(false) P:setInitiateAttack(false) end)
end

local weapons = {
  {"bat", "Base.BaseballBat", true}, {"knife", "Base.KitchenKnife", false}}
local dists = {0.4, 0.8, 1.0, 1.2, 1.3, 1.5, 1.8, 2.0, 2.5}
local degs = {0, 20, 40, 41.4, 60, 80, 100, 120, 180}
for _, w in ipairs(weapons) do
  local it = instanceItem(w[2])
  if it then
    P:getInventory():AddItem(it); P:setPrimaryHandItem(it); if w[3] then P:setSecondaryHandItem(it) else P:setSecondaryHandItem(nil) end
    ctx.emit({tag = "weapon", name = w[1], minRange = it:getMinRange(), maxRange = it:getMaxRange(), minAngle = it:getMinAngle(), maxAngle = it:getMaxAngle(), twoHand = it:isTwoHandWeapon()})
    for _, d in ipairs(dists) do
      for _, a in ipairs(degs) do trial("ring", w[1], d, a) end
    end
  else ctx.emit({tag = "noitem", name = w[1]}) end
end
-- shove (bare hands)
P:setPrimaryHandItem(nil); P:setSecondaryHandItem(nil)
for _, d in ipairs(dists) do
  for _, a in ipairs(degs) do trial("shove", "bare", d, a, function(p) p:setDoShove(true) end) end
end
clear_zombies()
