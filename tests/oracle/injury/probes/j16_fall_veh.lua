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

local function stats(rs)
  local n, dead, sev, parts = #rs, 0, 0, 0
  local scr, fr, cut, deep, bite = 0, 0, 0, 0, 0
  local hs = {}
  for _, r in ipairs(rs) do
    if r.dead or r.health <= 0 then dead = dead + 1 end
    hs[#hs + 1] = string.format("%.1f", r.health)
    for p in string.gmatch(r.wounds, "[^,]+") do
      parts = parts + 1
      if string.find(p, "scratch") then scr = scr + 1 end
      if string.find(p, "fracture") then fr = fr + 1 end
      if string.find(p, "cut") then cut = cut + 1 end
      if string.find(p, "deep") then deep = deep + 1 end
    end
  end
  return {n = n, dead = dead, damaged_parts = parts, scratch = scr, fracture = fr, cut = cut, deep = deep, healths = table.concat(hs, " ")}
end
-- A. falls by starting height (levels), 40 each
local bx, by = math.floor(bot:getX()) + 5, math.floor(bot:getY()) + 4
for z = 1, 8 do pcall(function() getCell():createNewGridSquare(bx, by, z, true) end) end
for _, h in ipairs({1.5, 2.5, 3.5, 3.99, 4.01, 4.5, 5.5, 7.5}) do
  local rs = {}
  for rep = 1, 40 do
    breathe()
    local ok, r = pcall(fall, h, bx, by)
    if ok then rs[#rs + 1] = r end
  end
  local st = stats(rs)
  st.kind = "fallE"; st.h = h; st.upd = rs[1] and rs[1].upd; st.lfs = rs[1] and rs[1].maxlfs
  ctx.emit(st)
end
-- B. vehicle hits: options 0 to 5, speeds, 12 each
local veh = spawn_car("Base.CarNormal")
ctx.tick(2)
if veh then
  local keep = optget("DamageToPlayerFromHitByACar")
  for _, ov in ipairs({2, 3, 4, 5}) do
    opt("DamageToPlayerFromHitByACar", ov)
    for _, sp in ipairs({2, 3, 5, 8, 12, 20, 30, 40, 60, 90}) do
      local rs = {}
      for rep = 1, 12 do
        breathe()
        local p = newp()
        local bd = p:getBodyDamage()
        local ok, r = pcall(function() return p:onHitByVehicleApplyDamage(veh, sp) end)
        rs[#rs + 1] = {health = bd:getHealth(), wounds = kinds(bd), dead = p:isDead()}
      end
      local st = stats(rs)
      st.kind = "vehE"; st.option = ov; st.speed = sp
      ctx.emit(st)
    end
  end
  opt("DamageToPlayerFromHitByACar", keep)
end
