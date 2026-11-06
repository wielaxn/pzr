-- j14: falls over a column of squares made by the script (the world has no squares in the air), and the character-level health after a vehicle hit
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
    if bp:getHealth() < 99.99 then k[#k + 1] = string.format("h%.1f", bp:getHealth()) end
    if #k > 0 then t[#t + 1] = PARTS[i + 1] .. ":" .. table.concat(k, "+") end
  end
  return table.concat(t, ",")
end
local function g(p, f) local ok, v = pcall(function() return p[f](p) end) if ok then return v end return "err" end
setm(4.5)
local function fall(h, x, y, traits)
  local q = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), x + 0.5, y + 0.5, h)
  if traits then for _, tr in ipairs(traits) do pcall(function() q:getCharacterTraits():add(CharacterTrait[tr]) end) end end
  local bd = q:getBodyDamage()
  local maxl, sev, fell, n = 0, "", false, 0
  for k = 1, 600 do
    q:update(); n = k
    local lfs = g(q, "getLastFallSpeed")
    if type(lfs) == "number" and lfs > maxl then maxl = lfs end
    local s = g(q, "getFallSpeedSeverity")
    if s ~= "None" and s ~= "err" then sev = tostring(s) end
    if g(q, "isbFalling") then fell = true end
    if fell and not g(q, "isbFalling") and q:getZ() < 0.05 then break end
  end
  return {z0 = h, z = q:getZ(), upd = n, maxlfs = maxl, sev = sev, fell = fell, health = bd:getHealth(), chealth = q:getHealth(), wounds = kinds(bd), dead = q:isDead(), ft = g(q, "getFallTime")}
end
-- vehicle hit on a character: the returned number against the sandbox options, and the character-level health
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
if veh then
  local keep = optget("DamageToPlayerFromHitByACar")
  for _, ov in ipairs({0, 1, 2, 3}) do
    opt("DamageToPlayerFromHitByACar", ov)
    for _, sp in ipairs({5, 20, 50}) do
      local p = newp()
      local bd = p:getBodyDamage()
      local ch0 = p:getHealth()
      local ok, r = pcall(function() return p:onHitByVehicleApplyDamage(veh, sp) end)
      ctx.emit({kind = "vehC", option = ov, speed = sp, ret = ok and r or tostring(r), ch0 = ch0, ch1 = p:getHealth(), bh = bd:getHealth(), wounds = kinds(bd)})
    end
  end
  opt("DamageToPlayerFromHitByACar", keep)
  local keep2 = optget("CarDamageOnImpact")
  for _, ov in ipairs({1, 2, 3, 4, 5}) do
    opt("CarDamageOnImpact", ov)
    local p = newp()
    local ok, r = pcall(function() return p:onHitByVehicleApplyDamage(veh, 30) end)
    ctx.emit({kind = "vehD", option = ov, ret = ok and r or tostring(r), ch1 = p:getHealth()})
  end
  opt("CarDamageOnImpact", keep2)
end

-- a free column near the bot
local bx, by = math.floor(bot:getX()) + 5, math.floor(bot:getY()) + 4
local made = {}
for z = 1, 7 do
  local ok, sq = pcall(function() return getCell():createNewGridSquare(bx, by, z, true) end)
  made[#made + 1] = z .. ":" .. tostring(ok) .. ":" .. tostring(sq)
end
ctx.emit({kind = "column", made = table.concat(made, " "), sq1 = tostring(getCell():getGridSquare(bx, by, 1)), sq3 = tostring(getCell():getGridSquare(bx, by, 3)), sq0 = tostring(getCell():getGridSquare(bx, by, 0))})
for _, h in ipairs({1.0, 1.5, 1.95, 2.5, 2.95, 3.5, 3.95, 4.95, 5.95, 6.95}) do
  for rep = 1, 6 do
    breathe()
    local ok, r = pcall(fall, h, bx, by)
    if ok then r.kind = "fallC"; r.h = h; r.rep = rep; ctx.emit(r) else ctx.emit({kind = "fallC", h = h, err = tostring(r)}) break end
  end
end
for _, tr in ipairs({"CLUMSY", "GRACEFUL", "OBESE", "OVERWEIGHT", "ATHLETIC", "UNFIT", "FIT", "THICK_SKINNED", "THIN_SKINNED"}) do
  for rep = 1, 6 do
    breathe()
    local ok, r = pcall(fall, 3.95, bx, by, {tr})
    if ok then r.kind = "fallD"; r.trait = tr; r.rep = rep; ctx.emit(r) else ctx.emit({kind = "fallD", trait = tr, err = tostring(r)}) break end
  end
end
