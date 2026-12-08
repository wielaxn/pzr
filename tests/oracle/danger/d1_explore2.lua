-- DANGER-PROBE-1 exploration 2 (server): how to get 2 and 3 attackers, a held weapon, a mask, traits, and what pain does at an update.
setm(4.5)
local function g(o, n, ...)
  local a = {...}
  local ok, v = pcall(function() return o[n](o, unpack(a)) end)
  if ok then return v end
  return "E:" .. tostring(v):sub(1, 80)
end
local p = newp()
local bd = p:getBodyDamage()
local px, py = p:getX(), p:getY()
-- attackers: real zombies placed round the player, aimed at it
local function mk(dx, dy)
  local list = addZombiesInOutfit(math.floor(bot:getX()) + 6, math.floor(bot:getY()), 0, 1, "Generic01", 0, false, false, false, false, false, false, 1.0)
  local z = list and list:get(0)
  ctx.emit({kind = "mk", list = tostring(list), z = tostring(z)})
  if z then z:setX(px + dx) z:setY(py + dy) end
  return z
end
local zs = {}
for _, d in ipairs({{0.6, 0}, {0.6, 0.3}, {0.5, -0.3}}) do local z = mk(d[1], d[2]) if z then zs[#zs + 1] = z end end
ctx.emit({kind = "made", n = #zs})
p:setForwardDirection(Vector2.new(-1, 0))
for i, z in ipairs(zs) do
  ctx.emit({kind = "z", i = i, x = z:getX() - px, y = z:getY() - py, state = tostring(g(z, "getCurrentStateName")), target = tostring(g(z, "getTarget")),
    setTarget = tostring(g(z, "setTarget", p)), after = tostring(g(z, "getTarget")), cs = tostring(g(z, "changeState", AttackState.instance()))})
end
ctx.tick(1)
for i, z in ipairs(zs) do ctx.emit({kind = "z2", i = i, state = tostring(g(z, "getCurrentStateName")), target = tostring(g(z, "getTarget")), x = z:getX() - px, y = z:getY() - py}) end
ctx.emit({kind = "att", n = tostring(g(p, "getSurroundingAttackingZombies"))})
ctx.emit({kind = "att_true", n = tostring(g(p, "getSurroundingAttackingZombies", true)), n2 = tostring(g(p, "getSurroundingAttackingZombies", false))})
-- weapon
local bat = instanceItem("Base.BaseballBat")
p:getInventory():AddItem(bat)
ctx.emit({kind = "bat", set = tostring(g(p, "setPrimaryHandItem", bat)), cat = tostring(g(bat, "getCategories")), mod = tostring(g(p, "getMeleeCombatMod")), lvl = tostring(g(p, "getWeaponLevel"))})
for _, l in ipairs({0, 1, 3, 5, 10}) do
  pcall(function() p:setPerkLevelDebug(Perks.Blunt, l) end)
  ctx.emit({kind = "batlvl", l = l, blunt = tostring(g(p, "getPerkLevel", Perks.Blunt)), mod = tostring(g(p, "getMeleeCombatMod")), lvl = tostring(g(p, "getWeaponLevel"))})
end
-- pain after the call and after update
local z = zs[1] or IsoZombie.new(getCell())
z:setX(px + 1.5) z:setY(py) z:setZ(0)
for k = 1, 3 do
  bd:RestoreToFullHealth()
  p:getStats():set(CharacterStat.PAIN, 0)
  bd:AddRandomDamageFromZombie(z, "", -1)
  local row = {kind = "pain", k = k, p0 = stat(p, "PAIN")}
  p:update()
  row.p1 = stat(p, "PAIN")
  for j = 2, 12 do p:update() if j == 2 or j == 5 or j == 11 then row["p" .. j] = stat(p, "PAIN") end end
  row.overall = bd:getOverallBodyHealth()
  ctx.emit(row)
end
-- traits
local p2 = newp({"ThickSkinned"})
ctx.emit({kind = "trait", thick = tostring(g(p2:getCharacterTraits(), "get", CharacterTrait.THICK_SKINNED))})
ctx.emit({kind = "end"})
