-- j11: falls of a script-made character from a height (it falls by itself when made over open air) and hits by a vehicle
local function kinds(bd)
  local t = {}
  for i = 0, 16 do
    local bp = bd:getBodyPart(BodyPartType[PARTS[i + 1]])
    local k = {}
    if bp:bitten() then k[#k + 1] = "bite" end
    if bp:scratched() then k[#k + 1] = "scratch" end
    if bp:isCut() then k[#k + 1] = "cut" end
    if bp:isDeepWounded() then k[#k + 1] = "deep" end
    if bp:getFractureTime() > 0 then k[#k + 1] = string.format("fracture%.1f", bp:getFractureTime()) end
    if bp:getBurnTime() > 0 then k[#k + 1] = "burn" end
    if bp:getHealth() < 99.99 then k[#k + 1] = string.format("h%.1f", bp:getHealth()) end
    if #k > 0 then t[#t + 1] = PARTS[i + 1] .. ":" .. table.concat(k, "+") end
  end
  return table.concat(t, ",")
end
local function g(p, f) local ok, v = pcall(function() return p[f](p) end) if ok then return v end return "err" end
setm(4.5)
local function fall(h, traits)
  local ok, p = pcall(function()
    local q = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + 3 + (h * 0), bot:getY() + 2, h)
    if traits then for _, tr in ipairs(traits) do q:getCharacterTraits():add(CharacterTrait[tr]) end end
    return q
  end)
  if not ok then return nil, tostring(p) end
  local bd = p:getBodyDamage()
  local z0 = p:getZ()
  local maxl, sev, n = 0, "", 0
  local fell = false
  for k = 1, 400 do
    p:update(); n = k
    local lfs = g(p, "getLastFallSpeed")
    if type(lfs) == "number" and lfs > maxl then maxl = lfs end
    local s = g(p, "getFallSpeedSeverity")
    if s ~= "None" and s ~= "err" then sev = tostring(s) end
    if g(p, "isbFalling") then fell = true end
    if fell and not g(p, "isbFalling") and p:getZ() < 0.05 then break end
  end
  return {z0 = z0, z = p:getZ(), upd = n, maxlfs = maxl, sev = sev, fell = fell, health = bd:getHealth(), wounds = kinds(bd), dead = p:isDead(), ft = g(p, "getFallTime")}
end
-- A. heights over open air (the squares above the ground exist for the first level only)
for _, h in ipairs({1.0, 1.25, 1.5, 1.75, 1.95}) do
  for rep = 1, 12 do
    breathe()
    local r, err = fall(h)
    if r then r.kind = "fallA"; r.h = h; r.rep = rep; ctx.emit(r) else ctx.emit({kind = "fallA", h = h, err = err}) break end
  end
end
-- B. traits at 1.95
for _, tr in ipairs({"CLUMSY", "GRACEFUL", "OBESE", "OVERWEIGHT", "ATHLETIC", "FIT", "UNFIT", "WEAK", "FEEBLE", "THICK_SKINNED", "THIN_SKINNED"}) do
  for rep = 1, 10 do
    breathe()
    local r, err = fall(1.95, {tr})
    if r then r.kind = "fallB"; r.trait = tr; r.rep = rep; ctx.emit(r) else ctx.emit({kind = "fallB", trait = tr, err = err}) break end
  end
end
-- C. vehicle hits on a character (the vehicle stands still: the call is given the speed)
local function spawn_car(name)
  for k = 0, 40 do
    local sq = getCell():getGridSquare(math.floor(bot:getX()) + 4 + 3 * (k % 8), math.floor(bot:getY()) + 3 * math.floor(k / 8), 0)
    if sq then
      local v = addVehicleDebug(name, IsoDirections.N, nil, sq)
      if v and v:getMass() > 0 then return v end
      if v then pcall(function() v:permanentlyRemove() end) end
    end
  end
  return nil
end
local veh = spawn_car("Base.CarNormal")
ctx.tick(2)
ctx.emit({kind = "veh", have = veh ~= nil, mass = veh and veh:getMass() or 0, opts = optget("CarDamageOnImpact") .. "/" .. optget("DamageToPlayerFromHitByACar") .. "/" .. tostring(optget("PlayerDamageFromCrash"))})
if veh then
  for _, sp in ipairs({0, 1, 3, 5, 8, 12, 20, 30, 50}) do
    for rep = 1, 8 do
      breathe()
      local p = newp()
      local bd = p:getBodyDamage()
      local ok, r = pcall(function() return p:onHitByVehicleApplyDamage(veh, sp) end)
      ctx.emit({kind = "vehA", speed = sp, ok = ok, ret = ok and r or tostring(r), health = bd:getHealth(), wounds = kinds(bd), dead = p:isDead()})
    end
  end
  for _, sp in ipairs({1, 5, 10, 20, 40}) do
    for rep = 1, 6 do
      breathe()
      local p = newp()
      local bd = p:getBodyDamage()
      local ok, r = pcall(function() return p:applyDamageFromVehicleHit(veh, sp, 1.0) end)
      ctx.emit({kind = "vehB", speed = sp, ok = ok, ret = ok and r or tostring(r), health = bd:getHealth(), wounds = kinds(bd), dead = p:isDead()})
    end
  end
end
