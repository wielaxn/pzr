-- i11: wounds from a zombie attack called on the body (N draws: part, kind) and a fall (fall time against damage)
local zz = IsoZombie.new(getCell())
zz:setX(bot:getX() + 3); zz:setY(bot:getY()); zz:setZ(0)
local function kinds(bd)
  local t = {}
  for i = 0, 16 do
    local bp = bd:getBodyPart(BodyPartType[PARTS[i + 1]])
    local k = {}
    if bp:bitten() then k[#k + 1] = "bite" end
    if bp:scratched() then k[#k + 1] = "scratch" end
    if bp:isCut() then k[#k + 1] = "cut" end
    if bp:deepWounded() then k[#k + 1] = "deep" end
    if bp:bleeding() then k[#k + 1] = "bleed" end
    if #k > 0 then t[#t + 1] = PARTS[i + 1] .. ":" .. table.concat(k, "+") end
  end
  return table.concat(t, ",")
end
local counts = {}
local ok0, e0
for i = 1, 400 do
  breathe()
  local p = newp()
  local bd = p:getBodyDamage()
  local ok, e = pcall(function() return bd:AddRandomDamageFromZombie(zz, "Bite") end)
  if i == 1 then ok0, e0 = ok, e end
  local key = ok and kinds(bd) or ("err")
  counts[key] = (counts[key] or 0) + 1
end
ctx.emit({kind = "zrandom", first_ok = ok0, first = tostring(e0), counts = counts})
-- with zombie signature variants (only after the first has been seen to fail)
for _, v in ipairs({"AddRandomDamageFromZombie(zz)", "DamageFromWeapon"}) do ctx.emit({kind = "zvariant", v = v}) end
-- a fall: fall time against the damage
for _, ft in ipairs({0, 5, 10, 15, 20, 30, 40, 60, 100}) do
  local sum, hp, n, fr = 0, 0, 0, 0
  local res = {}
  for i = 1, 10 do
    breathe()
    local p = newp()
    p:setbFalling(true)
    p:setFallTime(ft)
    p:setLastFallSpeed(ft / 10)
    p:update()
    local bd = p:getBodyDamage()
    res[#res + 1] = string.format("%.2f", bd:getHealth())
    n = n + 1
  end
  ctx.emit({kind = "fall", ft = ft, health = table.concat(res, ";")})
end
ctx.emit({kind = "end"})
