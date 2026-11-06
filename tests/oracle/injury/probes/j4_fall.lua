-- j4: fall injury on a script-made character. Scout: (1) the character made at height h over open air; (2) the falling flag and fall time set on the ground, then updated.
local T0 = ctx.ms()
local function kinds(bd)
  local t = {}
  for i = 0, 16 do
    local bp = bd:getBodyPart(BodyPartType[PARTS[i + 1]])
    local k = {}
    if bp:bitten() then k[#k + 1] = "bite" end
    if bp:scratched() then k[#k + 1] = "scratch" end
    if bp:isCut() then k[#k + 1] = "cut" end
    if bp:deepWounded() then k[#k + 1] = "deep" end
    if bp:getFractureTime() > 0 then k[#k + 1] = "fracture" end
    if bp:getHealth() < 99.99 then k[#k + 1] = string.format("h%.1f", bp:getHealth()) end
    if #k > 0 then t[#t + 1] = PARTS[i + 1] .. ":" .. table.concat(k, "+") end
  end
  return table.concat(t, ",")
end
local function g(p, f) local ok, v = pcall(function() return p[f](p) end) if ok then return v end return "err" end
local function state(p)
  return {z = p:getZ(), fall = g(p, "isbFalling"), ft = g(p, "getFallTime"), lfs = g(p, "getLastFallSpeed"), sev = g(p, "getFallSpeedSeverity"), fz = g(p, "getFallZ"), dead = p:isDead(), health = p:getBodyDamage():getHealth()}
end
setm(4.5)
-- 1. height: the character made at z = h
for _, h in ipairs({1, 2, 3, 4, 6}) do
  local ok, e = pcall(function()
    local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + 3, bot:getY() + 2, h)
    local bd = p:getBodyDamage()
    local row = {kind = "fall_h", h = h, s0 = state(p), sq = tostring(p:getCurrentSquare())}
    for k = 1, 30 do p:update() end
    row.s30 = state(p); row.wounds = kinds(bd); row.dead = p:isDead()
    ctx.emit(row)
  end)
  if not ok then ctx.emit({kind = "fall_h", h = h, err = tostring(e)}) end
  ctx.tick(1)
end
-- 2. falling flag and fall time on the ground
for _, ft in ipairs({0, 10, 30, 60, 100, 200}) do
  local p = newp()
  local bd = p:getBodyDamage()
  p:setbFalling(true)
  p:setFallTime(ft)
  local s0 = state(p)
  p:update()
  local s1 = state(p)
  for k = 1, 5 do p:update() end
  ctx.emit({kind = "fall_ft", ft = ft, s0 = s0, s1 = s1, s5 = state(p), wounds = kinds(bd)})
  ctx.tick(1)
end
-- 3. last fall speed
for _, sp in ipairs({0.1, 0.5, 1, 2, 5}) do
  local p = newp()
  local bd = p:getBodyDamage()
  p:setbFalling(true)
  p:setLastFallSpeed(sp)
  p:setFallTime(40)
  p:update()
  for k = 1, 5 do p:update() end
  ctx.emit({kind = "fall_ls", sp = sp, s = state(p), wounds = kinds(bd)})
  ctx.tick(1)
end
