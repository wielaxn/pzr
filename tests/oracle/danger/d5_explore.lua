-- DANGER-PROBE-5 exploration (server): the infection path on a script-made player updated with p:update().
local gt = getGameTime()
local function g(o, n, ...)
  local a = {...}
  local ok, v = pcall(function() return o[n](o, unpack(a)) end)
  if ok then return v end
  return "E:" .. tostring(v):sub(1, 80)
end
for _, mort in ipairs({1, 2, 3}) do
  opt("ZombieLore.Mortality", mort)
  local p = newp()
  local bd = p:getBodyDamage()
  local h0 = g(p, "getHoursSurvived")
  ctx.emit({kind = "t0", mort = mort, hs = h0, inf = tostring(g(bd, "IsInfected")), mult = gt:getMultiplier(), wage = gt:getWorldAgeHours()})
  ctx.emit({kind = "inf", set = tostring(g(bd, "setInfected", true))})
  for k = 1, 12 do
    breathe()
    p:update()
    ctx.emit({kind = "u", mort = mort, k = k, hs = g(p, "getHoursSurvived"), wage = gt:getWorldAgeHours(), health = bd:getHealth(), overall = bd:getOverallBodyHealth(), inf = tostring(bd:IsInfected()), itime = bd:getInfectionTime(),
      dur = bd:getInfectionMortalityDuration(), app = bd:getApparentInfectionLevel(), lvl = g(bd, "getInfectionLevel"), dead = p:isDead(), sick = moodle(p, "SICK")})
    if p:isDead() then break end
  end
end
ctx.emit({kind = "end"})
