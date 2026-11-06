-- i7: zombie infection. Mortality option against the drawn duration; the time course of the statistics and the moodles; death
local function mort(v) so:getOptionByName("ZombieLore.Mortality"):setValue(v) end
local function stats(p)
  return {inf = stat(p, "ZOMBIE_INFECTION"), fever = stat(p, "ZOMBIE_FEVER"), sick = stat(p, "SICKNESS"), pain = stat(p, "PAIN"), temp = stat(p, "TEMPERATURE"), fat = stat(p, "FATIGUE"), anger = stat(p, "ANGER")}
end
local KINDS = {"inf", "bite_torso", "bite_hand"}
-- 1: drawn durations (N each) per mortality option
for opt = 1, 7 do
  mort(opt)
  local sum, sum2, lo, hi, n, tsum = 0, 0, 1e18, -1e18, 0, 0
  local vals = {}
  for i = 1, 60 do
    breathe()
    local p = newp()
    local bd = p:getBodyDamage()
    bd:setInfected(true)
    p:update()
    local d = bd:getInfectionMortalityDuration()
    vals[#vals + 1] = d
    sum = sum + d; sum2 = sum2 + d * d; n = n + 1
    if d < lo then lo = d end
    if d > hi then hi = d end
    tsum = tsum + bd:getInfectionTime()
  end
  ctx.emit({kind = "mort", opt = opt, n = n, mean = sum / n, sd = math.sqrt(math.max(0, sum2 / n - (sum / n) ^ 2)), min = lo, max = hi, itime = tsum / n, sample = table.concat({vals[1], vals[2], vals[3], vals[4], vals[5]}, ";")})
end
-- 2: time course at a large multiplier, by option; one update is m / (2 * minutes per day) game minutes
local function course(opt, m, maxupd, label, how)
  mort(opt)
  setm(m)
  local p = newp()
  local bd = p:getBodyDamage()
  if how == "bite" then bd:getBodyPart(BodyPartType.Torso_Upper):SetBitten(true) else bd:setInfected(true) end
  local upd = 0
  local gm = gt:getMultiplier()
  local last_report = -1
  while upd < maxupd do
    if upd % 100 == 0 then
      local s = stats(p)
      ctx.emit({kind = "course", label = label, opt = opt, m = gm, upd = upd, minutes = upd * gm / 180, dead = p:isDead(), health = bd:getHealth(), infected = bd:IsInfected(), mtime = bd:getInfectionMortalityDuration(), itime = bd:getInfectionTime(), apparent = bd:getApparentInfectionLevel(), s = s, sick_m = moodle(p, "SICK"), zomb_m = moodle(p, "ZOMBIE")})
    end
    if p:isDead() then break end
    breathe()
    p:update()
    upd = upd + 1
  end
  local s = stats(p)
  ctx.emit({kind = "courseend", label = label, opt = opt, upd = upd, minutes = upd * gm / 180, dead = p:isDead(), health = bd:getHealth(), s = s})
end
course(2, 4.5, 3000, "opt2")
course(3, 4.5, 3000, "opt3")
course(4, 20, 6000, "opt4")
course(5, 20, 6000, "opt5")
ctx.emit({kind = "end"})
