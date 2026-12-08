-- DANGER-PROBE-5 part III (second bot run: Mortality 5 with the body kept fed, and the fake infection without a bite wound)
-- (first run: d5_bot.lua) DANGER-PROBE-5 part II (server, joined after tests/oracle/injury/probes/lib.lua): the connected bot's own character, simulated by the server, infected by the flag;
-- the infection follows the character's hours, so the script lets server updates pass (the multiplier sets the game time of one update) and reads every `every` updates:
--   C  Mortality 3, 4 and 5: the infection statistic, the overall health, the Sick level, the fever and the temperature until the statistic reaches 99.5 (the bot is cured)
--   D  Mortality 7: a bite on a part of the bot (the fake infection): the fever statistic against the updates, health, the temperature, until 29,000 updates
--   Z  the last run lets Mortality 3 run to the death (the update the character dies at, the health and the statistic there)
local b = bot
local bd = b:getBodyDamage()
local function mort(v) opt("ZombieLore.Mortality", v) end
local function reset()
  bd:setInfected(false)
  bd:RestoreToFullHealth()
  b:setReduceInfectionPower(0)
  for _, n in ipairs({"HUNGER", "THIRST", "FATIGUE", "PAIN"}) do b:getStats():set(CharacterStat[n], 0) end
  ctx.tick(3)
end
local function row(k, extra)
  local r = {kind = "u", k = k, h = bd:getHealth(), ov = bd:getOverallBodyHealth(), app = bd:getApparentInfectionLevel(), inf = stat(b, "ZOMBIE_INFECTION"), sick = stat(b, "SICKNESS"), sm = moodle(b, "SICK"),
    fev = stat(b, "ZOMBIE_FEVER"), temp = stat(b, "TEMPERATURE"), dead = b:isDead(), hs = b:getHoursSurvived(), wage = getGameTime():getWorldAgeHours()}
  for kk, v in pairs(extra or {}) do r[kk] = v end
  return r
end
local function curve(mt, mult, every, rep, tolerate_death)
  mort(mt)
  reset()
  setm(mult)
  bd:setInfected(true)
  ctx.tick(2)
  local dur, t0 = bd:getInfectionMortalityDuration(), bd:getInfectionTime()
  ctx.emit({kind = "Cstart", mortality = mt, rep = rep, mult = mult, dur = dur, itime = t0, hs = b:getHoursSurvived(), perTick = nil})
  local rows = {}
  local k = 0
  while k < 120000 do
    k = k + 1
    ctx.tick(1)
    if k % 5 == 0 then for _, n in ipairs({"HUNGER", "THIRST", "FATIGUE"}) do b:getStats():set(CharacterStat[n], 0) end end
    local app = bd:getApparentInfectionLevel()
    if k % every == 0 or app > 70 or b:isDead() then
      rows[#rows + 1] = string.format("%d:%.4f:%.3f:%.3f:%d:%.4f:%.3f:%.3f:%s:%.5f", k, app, bd:getHealth(), bd:getOverallBodyHealth(), moodle(b, "SICK"), stat(b, "SICKNESS"), stat(b, "ZOMBIE_FEVER"), stat(b, "TEMPERATURE"),
        tostring(b:isDead()), b:getHoursSurvived())
    end
    if b:isDead() then break end
    if app >= 99.5 and not tolerate_death then break end
    if #rows >= 2500 then break end
    if k >= 6000 then break end
  end
  ctx.emit({kind = "C", mortality = mt, rep = rep, mult = mult, dur = dur, itime = t0, ticks = k, fields = "k:apparent:health:overall:sickmoodle:sickstat:fever:temp:dead:hours_survived", rows = table.concat(rows, " ")})
  setm(4.5)
end
-- how long is one update at each multiplier
for _, m in ipairs({0.3, 4.5, 30, 150}) do
  setm(m)
  local h0 = b:getHoursSurvived()
  for i = 1, 60 do ctx.tick(1) end
  ctx.emit({kind = "rate", mult = m, hours_per_update = (b:getHoursSurvived() - h0) / 60, seconds_per_update = (b:getHoursSurvived() - h0) / 60 * 3600})
end
for rep = 1, 2 do curve(5, 150, 3, rep) end
-- D: Mortality 7, a bite on a part of the bot
do
  mort(7)
  reset()
  setm(30)
  bd:getBodyPart(BodyPartType.Torso_Upper):SetFakeInfected(true)
  ctx.tick(2)
  ctx.emit({kind = "D0", infected = tostring(bd:IsInfected()), fake = tostring(bd:getBodyPart(BodyPartType.Torso_Upper):IsFakeInfected()), dur = bd:getInfectionMortalityDuration()})
  local rows = {}
  for k = 1, 9000 do
    ctx.tick(1)
    if k % 20 == 0 then
      for _, n in ipairs({"HUNGER", "THIRST", "FATIGUE"}) do b:getStats():set(CharacterStat[n], 0) end
    end
    if k % 200 == 0 or b:isDead() then
      rows[#rows + 1] = string.format("%d:fev=%.3f:h=%.2f:t=%.2f:sm=%d:sick=%.3f:dead=%s:inf=%s", k, stat(b, "ZOMBIE_FEVER"), bd:getHealth(), stat(b, "TEMPERATURE"), moodle(b, "SICK"), stat(b, "SICKNESS"), tostring(b:isDead()), tostring(bd:IsInfected()))
    end
    if b:isDead() then break end
  end
  ctx.emit({kind = "D", rows = table.concat(rows, " ")})
end
-- Z: the death of a Mortality 3 infection
ctx.emit({kind = "end"})
