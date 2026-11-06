-- i15: zombie infection against the world clock (the infection runs on world hours, not on updates)
local function setclock(age)
  local n = math.floor(age / 24)
  local h = age - 24 * n + 7
  if h >= 24 then h = h - 24 end
  gt:setNightsSurvived(n); gt:setTimeOfDay(h)
end
local function mort(v) so:getOptionByName("ZombieLore.Mortality"):setValue(v) end
local function st(p) return {inf = stat(p, "ZOMBIE_INFECTION"), fever = stat(p, "ZOMBIE_FEVER"), sick = stat(p, "SICKNESS"), temp = stat(p, "TEMPERATURE"), pain = stat(p, "PAIN")} end
setm(4.5)
local function course(opt, dt, steps, label, how)
  mort(opt)
  local base = 100
  setclock(base)
  local p = newp()
  local bd = p:getBodyDamage()
  if how == "bite" then bd:getBodyPart(BodyPartType.Torso_Upper):SetBitten(true) else bd:setInfected(true) end
  p:update()
  local dur0 = bd:getInfectionMortalityDuration()
  for k = 1, steps do
    breathe()
    setclock(base + k * dt)
    p:update()
    local s = st(p)
    ctx.emit({kind = "icourse", label = label, opt = opt, k = k, hours = k * dt, dur = dur0, dead = p:isDead(), health = bd:getHealth(), apparent = bd:getApparentInfectionLevel(), itime = bd:getInfectionTime(), inf = s.inf, fever = s.fever, sick = s.sick, temp = s.temp, pain = s.pain, sick_m = moodle(p, "SICK"), zombie_m = moodle(p, "ZOMBIE"), infected = bd:IsInfected()})
    if p:isDead() then break end
  end
end
course(2, 0.002, 20, "opt2 (0-30 s)")
course(3, 0.004, 20, "opt3 (30-60 s)")
course(4, 0.5, 30, "opt4")
course(5, 3, 30, "opt5")
course(6, 12, 40, "opt6")
course(5, 3, 30, "opt5 bite", "bite")
ctx.emit({kind = "end"})
