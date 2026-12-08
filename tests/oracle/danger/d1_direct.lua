-- DANGER-PROBE-1, part I (server, joined after tests/oracle/injury/probes/lib.lua): direct calls of the engine's zombie-attack-on-body call
-- (BodyDamage:AddRandomDamageFromZombie(zombie, reaction, -1): the part is the engine's own draw) on a script-made, naked, standing player with a zombie that is
-- placed on a side of it. One "ser" row per series: counts and the raw list of calls ("kind part loss", kind n none, s scratch, c laceration, b bite, d deep).
-- Cells (Pz.d1.cells): sides (A: front, behind, left, right, 1000 each), eight (the side test at 8 and 72 directions), pain (A: the Pain statistic at the call and later,
-- 200 calls per side), crawler (C), bat (D: weapon skill 0, 3, 5, 10), trait (E: Thick and Thin Skinned front), order (F: the same behind and at the sides with a bat at 5),
-- rear (G), mask (H). Every series is 6000 calls (D1.N) unless said.
local D1 = { N = 6000 }
local function g(o, n, ...)
  local a = {...}
  local ok, v = pcall(function() return o[n](o, unpack(a)) end)
  if ok then return v end
  return "E:" .. tostring(v):sub(1, 80)
end
local function zombie()
  local z = IsoZombie.new(getCell())
  z:setZ(0)
  return z
end
local function setup(traits)
  local p = newp()
  for _, t in ipairs(traits or {}) do p:getCharacterTraits():add(CharacterTrait[t]) end
  return p
end
-- the zombie at distance d from the player in the direction `deg` (degrees, 0 = +x) with the player facing +x
local function put(p, z, deg, d)
  local a = math.rad(deg)
  z:setX(p:getX() + d * math.cos(a)) z:setY(p:getY() + d * math.sin(a))
  p:setForwardDirection(Vector2.new(1, 0))
end
local function kindOf(bp)
  if bp:bitten() then return "b" elseif bp:isCut() then return "c" elseif bp:scratched() then return "s" elseif bp:isDeepWounded() then return "d" end
  return nil
end
-- one call; returns kind (n none), part index (-1), loss of that part, burst (pain right after the call)
local function oneCall(p, bd, z, text)
  bd:RestoreToFullHealth()
  p:getStats():set(CharacterStat.PAIN, 0)
  bd:AddRandomDamageFromZombie(z, text or "", -1)
  local pain = stat(p, "PAIN")
  for i = 0, 16 do
    local bp = bd:getBodyPart(BodyPartType.FromIndex(i))
    local k = kindOf(bp)
    if k then return k, i, 100 - bp:getHealth(), pain end
  end
  return "n", -1, 0, pain
end
local function series(tag, p, z, N, extra)
  local bd = p:getBodyDamage()
  local raw, cnt = {}, {}
  for i = 1, N do
    if i % 25 == 0 then breathe() end
    local k, part, loss, pain = oneCall(p, bd, z)
    cnt[k] = (cnt[k] or 0) + 1
    raw[#raw + 1] = string.format("%s%d %.3f %.2f", k, part, loss, pain)
  end
  local row = {kind = "ser", tag = tag, N = N, count = cnt, side = tostring(g(p, "testDotSide", z)), melee = g(p, "getMeleeCombatMod"), wlevel = g(p, "getWeaponLevel"),
    attackers = g(p, "getSurroundingAttackingZombies"), rear = optget("RearVulnerability"), raw = table.concat(raw, ";")}
  for k, v in pairs(extra or {}) do row[k] = v end
  ctx.emit(row)
end
local SIDES = { front = 0, behind = 180, left = 90, right = 270 }
local function cell(name) return not Pz or not Pz.d1 or not Pz.d1.cells or Pz.d1.cells[name] end
-- the cells run in this order; the file is run once with all of them
-- A. sides, naked, weapon level 0
for _, name in ipairs({"front", "behind", "left", "right"}) do
  local p = setup() local z = zombie() put(p, z, SIDES[name], 1.5)
  series("A_" .. name, p, z, D1.N)
end
-- the side test at eight and 72 directions (distance 1.5), the player facing +x, and at three distances
do
  local p = setup() local z = zombie()
  local rows = {}
  for deg = 0, 355, 5 do put(p, z, deg, 1.5) rows[#rows + 1] = deg .. ":" .. tostring(g(p, "testDotSide", z)) end
  ctx.emit({kind = "sidescan", d = 1.5, facing = "+x", v = table.concat(rows, " ")})
  rows = {}
  for deg = 0, 355, 45 do for _, d in ipairs({0.5, 3, 8}) do put(p, z, deg, d) rows[#rows + 1] = deg .. "@" .. d .. ":" .. tostring(g(p, "testDotSide", z)) end end
  ctx.emit({kind = "sidescan", facing = "+x", v = table.concat(rows, " ")})
  -- the player facing the other three axes and a diagonal: is the side relative to the facing?
  for _, f in ipairs({{0, 1}, {-1, 0}, {0, -1}, {0.7071, 0.7071}}) do
    rows = {}
    for deg = 0, 355, 45 do
      local a = math.rad(deg)
      z:setX(p:getX() + 1.5 * math.cos(a)) z:setY(p:getY() + 1.5 * math.sin(a))
      p:setForwardDirection(Vector2.new(f[1], f[2]))
      rows[#rows + 1] = deg .. ":" .. tostring(g(p, "testDotSide", z))
    end
    ctx.emit({kind = "sidescan", d = 1.5, facing = f[1] .. "," .. f[2], v = table.concat(rows, " ")})
  end
end
-- the Pain statistic at the call and after one, two, five, ten updates (script-made player, p:update()); 150 calls per side; overall health after the first update
for _, name in ipairs({"front", "behind", "left"}) do
  local p = setup() local z = zombie() put(p, z, SIDES[name], 1.5)
  local bd = p:getBodyDamage()
  local rows = {}
  for i = 1, 150 do
    if i % 10 == 0 then breathe() end
    bd:RestoreToFullHealth()
    p:getStats():set(CharacterStat.PAIN, 0)
    p:update()   -- settle the restore
    p:getStats():set(CharacterStat.PAIN, 0)
    bd:AddRandomDamageFromZombie(z, "", -1)
    local k, part, loss = "n", -1, 0
    for j = 0, 16 do local bp = bd:getBodyPart(BodyPartType.FromIndex(j)) local kk = kindOf(bp) if kk then k, part, loss = kk, j, 100 - bp:getHealth() break end end
    local p0 = stat(p, "PAIN")
    local ov0 = bd:getOverallBodyHealth()
    p:update()
    local p1, ov1 = stat(p, "PAIN"), bd:getOverallBodyHealth()
    local ps = {}
    for u = 2, 10 do p:update() if u == 2 or u == 5 or u == 10 then ps[#ps + 1] = string.format("%.3f", stat(p, "PAIN")) end end
    rows[#rows + 1] = string.format("%s%d %.3f p0=%.3f p1=%.3f p2,5,10=%s ov0=%.4f ov1=%.4f", k, part, loss, p0, p1, table.concat(ps, ","), ov0, ov1)
  end
  ctx.emit({kind = "pain", tag = "pain_" .. name, N = 150, raw = table.concat(rows, ";")})
end
-- C. a crawler
for _, name in ipairs({"front", "behind"}) do
  local p = setup() local z = zombie() z:setCrawler(true) put(p, z, SIDES[name], 1.5)
  series("C_crawler_" .. name, p, z, D1.N, {crawling = g(z, "isCrawling")})
end
-- D. a held bat at weapon skill 0, 3, 5, 10, zombie in front
for _, lvl in ipairs({0, 3, 5, 10}) do
  local p = setup() local z = zombie() put(p, z, 0, 1.5)
  local bat = instanceItem("Base.BaseballBat") p:getInventory():AddItem(bat) p:setPrimaryHandItem(bat)
  p:setPerkLevelDebug(Perks.Blunt, lvl)
  series("D_bat" .. lvl .. "_front", p, z, D1.N, {skill = lvl})
end
-- E. Thick and Thin Skinned, front, hands empty
for _, tr in ipairs({"THICK_SKINNED", "THIN_SKINNED"}) do
  local p = setup({tr}) local z = zombie() put(p, z, 0, 1.5)
  series("E_" .. tr .. "_front", p, z, D1.N, {trait = tostring(g(p, "hasTrait", CharacterTrait[tr]))})
end
-- F. Thick and Thin Skinned and none, bat at skill 5, behind, left, right
for _, tr in ipairs({"", "THICK_SKINNED", "THIN_SKINNED"}) do
  for _, name in ipairs({"behind", "left", "right"}) do
    local p = setup(tr ~= "" and {tr} or nil) local z = zombie() put(p, z, SIDES[name], 1.5)
    local bat = instanceItem("Base.BaseballBat") p:getInventory():AddItem(bat) p:setPrimaryHandItem(bat)
    p:setPerkLevelDebug(Perks.Blunt, 5)
    series("F_bat5_" .. (tr == "" and "NONE" or tr) .. "_" .. name, p, z, D1.N)
  end
end
-- F2. the same without the bat, behind and left (the order matters only when the weapon term is not the bare -5: a control)
for _, tr in ipairs({"THICK_SKINNED", "THIN_SKINNED"}) do
  for _, name in ipairs({"behind", "left"}) do
    local p = setup({tr}) local z = zombie() put(p, z, SIDES[name], 1.5)
    series("F2_bare_" .. tr .. "_" .. name, p, z, D1.N)
  end
end
-- G. RearVulnerability 1, 2 (3 is the A cells)
for _, rv in ipairs({1, 2}) do
  opt("RearVulnerability", rv)
  for _, name in ipairs({"behind", "left"}) do
    local p = setup() local z = zombie() put(p, z, SIDES[name], 1.5)
    series("G_rear" .. rv .. "_" .. name, p, z, D1.N)
  end
end
opt("RearVulnerability", 3)
-- H. a zombie wearing a mask (no bite) or an eating mask (balaclava) or goggles (bites as usual), behind
for _, name in ipairs({"Base.Hat_DustMask", "Base.Hat_SurgicalMask", "Base.Hat_BandanaMask", "Base.Hat_GasMask", "Base.Hat_HockeyMask", "Base.Hat_BalaclavaFull", "Base.Glasses_SafetyGoggles"}) do
  local p = setup() local z = zombie() put(p, z, 180, 1.5)
  local item = instanceItem(name)
  z:getWornItems():clear()
  z:setWornItem(item:getBodyLocation(), item)
  series("H_" .. name:gsub("^Base%.", "") .. "_behind", p, z, 2000, {loc = tostring(item:getBodyLocation())})
end
ctx.emit({kind = "end"})
