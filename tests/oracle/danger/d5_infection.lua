-- DANGER-PROBE-5 (server, joined after tests/oracle/injury/probes/lib.lua): the zombie infection on script-made players updated with p:update() and the world clock moved by the
-- script (the infection runs on world hours: tests/oracle/injury/probes/i15_infection2.lua).
--   A  Mortality 1: N players infected by the flag: dead and health after the first update
--   B  the duration drawn at the start for Mortality 2 to 6 with none, Resilient and Prone to Illness: N draws each (the player's infection is cleared and started again)
--   (C and D are on the connected bot, d5_bot.lua: the infection runs on the character's own hours, which a script-made player does not accumulate)
--   E  Transmission 1 to 4 on a body never bitten
local function setclock(age)
  local n = math.floor(age / 24)
  local h = age - 24 * n + 7
  if h >= 24 then h = h - 24 end
  gt:setNightsSurvived(n); gt:setTimeOfDay(h)
end
local function mort(v) opt("ZombieLore.Mortality", v) end
local function g(o, n, ...)
  local a = {...}
  local ok, v = pcall(function() return o[n](o, unpack(a)) end)
  if ok then return v end
  return "E:" .. tostring(v):sub(1, 60)
end
setm(4.5)
-- A
for _, mt in ipairs({1}) do
  mort(mt)
  local dead, h, apparent = 0, {}, {}
  for i = 1, 20 do
    local p = newp()
    local bd = p:getBodyDamage()
    bd:setInfected(true)
    p:update()
    if p:isDead() then dead = dead + 1 end
    h[#h + 1] = string.format("%.1f", bd:getHealth())
    apparent[#apparent + 1] = string.format("%.1f", bd:getApparentInfectionLevel())
    breathe()
  end
  ctx.emit({kind = "A", mortality = mt, N = 20, dead = dead, health = table.concat(h, " "), apparent = table.concat(apparent, " ")})
end
-- A2: a bite (a part flagged bitten, Transmission 1) with Mortality 1: dead after one update?
do
  mort(1)
  local dead = 0
  for i = 1, 10 do
    local p = newp()
    p:getBodyDamage():getBodyPart(BodyPartType.Torso_Upper):SetBitten(true)
    p:update()
    if p:isDead() then dead = dead + 1 end
  end
  ctx.emit({kind = "A2", mortality = 1, N = 10, dead = dead})
end
-- B (a fresh player for every draw: the duration is drawn once per player)
for _, mt in ipairs({2, 3, 4, 5, 6}) do
  mort(mt)
  for _, tr in ipairs({"", "RESILIENT", "PRONE_TO_ILLNESS"}) do
    local sum, lo, hi, n, vals = 0, 1e9, -1e9, 0, {}
    for i = 1, 60 do
      local p = newp(tr ~= "" and {tr} or nil)
      local bd = p:getBodyDamage()
      bd:setInfected(true)
      p:update()
      local d = bd:getInfectionMortalityDuration()
      if type(d) == "number" and d > 0 then n = n + 1 sum = sum + d if d < lo then lo = d end if d > hi then hi = d end vals[#vals + 1] = string.format("%.5f", d) end
      if i % 10 == 0 then breathe() end
    end
    ctx.emit({kind = "B", mortality = mt, trait = tr == "" and "none" or tr, N = n, mean = n > 0 and sum / n or -1, min = lo, max = hi, vals = table.concat(vals, " ")})
  end
end
-- E
mort(5)
for _, tm in ipairs({1, 2, 3, 4}) do
  opt("ZombieLore.Transmission", tm)
  local inf, N = 0, 20
  for i = 1, N do
    local p = newp()
    p:update()
    if p:getBodyDamage():IsInfected() then inf = inf + 1 end
  end
  ctx.emit({kind = "E", transmission = tm, never_bitten_infected = inf, N = N})
end
opt("ZombieLore.Transmission", 1)
ctx.emit({kind = "end"})
