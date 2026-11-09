-- Statistics that no earlier spec had (spec/sim/player-stats.md PX1 to PX5): sanity, morale, anger, fitness, zombie fever (fake infection).
local ctx = ...
local bot = ctx.player()
local S = CharacterStat
local function fresh(dx) return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + (dx or 3), bot:getY(), 0) end
local function upd(p, n) for i = 1, n or 1 do p:update() end end
-- sanity by panic level (previous update's level), tired level 4
for _, panic in ipairs({0, 10, 40, 70, 90}) do
  local p = fresh(3)
  p:getStats():set(S.PANIC, panic); upd(p, 3)
  local s0 = p:getStats():get(S.SANITY); p:getStats():set(S.PANIC, panic)
  upd(p, 1)
  ctx.emit({tag = "sanity_panic", panic = panic, level = p:getMoodles():getMoodleLevel(MoodleType.PANIC), dsanity = p:getStats():get(S.SANITY) - s0, sanity = p:getStats():get(S.SANITY)})
end
do
  local p = fresh(4)
  p:getStats():set(S.FATIGUE, 0.95); upd(p, 3)
  local s0 = p:getStats():get(S.SANITY); p:getStats():set(S.FATIGUE, 0.95); upd(p, 1)
  ctx.emit({tag = "sanity_tired4", tired = p:getMoodles():getMoodleLevel(MoodleType.TIRED), dsanity = p:getStats():get(S.SANITY) - s0})
end
-- morale
for _, st in ipairs({{0.2, 0.0}, {0.2, 0.6}, {0.2, 0.3}}) do
  local p = fresh(5)
  p:getStats():set(S.MORALE, st[1]); p:getStats():set(S.STRESS, st[2])
  upd(p, 1)
  ctx.emit({tag = "morale", start = st[1], stress = st[2], after1 = p:getStats():get(S.MORALE)})
  upd(p, 5)
  ctx.emit({tag = "morale_after6", after6 = p:getStats():get(S.MORALE), stress_now = p:getStats():get(S.STRESS), nicotine_stress = p:getStats():getNicotineStress()})
end
-- anger
do
  local p = fresh(6)
  p:getStats():set(S.ANGER, 0.5)
  local a0 = p:getStats():get(S.ANGER); upd(p, 10)
  ctx.emit({tag = "anger", per_update = (p:getStats():get(S.ANGER) - a0) / 10, multiplier = getGameTime():getMultiplier(), dmpd = getGameTime():getDeltaMinutesPerDay()})
end
-- fitness statistic
for _, lv in ipairs({0, 3, 5, 7, 10}) do
  local p = fresh(7)
  p:setPerkLevelDebug(Perks.Fitness, lv); upd(p, 2)
  ctx.emit({tag = "fitness_stat", level = lv, stat = p:getStats():get(S.FITNESS)})
end
-- fake infection and fever
do
  local p = fresh(8)
  local bd = p:getBodyDamage()
  local ok, e = pcall(function() bd:getBodyPart(BodyPartType.Hand_L):SetFakeInfected(true) end)
  ctx.emit({tag = "fake_set", ok = ok, err = tostring(e)})
  upd(p, 1)
  local f0 = p:getStats():get(S.ZOMBIE_FEVER)
  upd(p, 50)
  ctx.emit({tag = "fever_growth", fake = tostring(pcall(function() return bd:isIsFakeInfected() end)) .. "/" .. tostring(select(2, pcall(function() return bd:IsFakeInfected() end))), fever_after_50 = p:getStats():get(S.ZOMBIE_FEVER) - f0,
    per_update = (p:getStats():get(S.ZOMBIE_FEVER) - f0) / 50, growth = bd:getInfectionGrowthRate(), infected = bd:IsInfected(), sick_level = p:getMoodles():getMoodleLevel(MoodleType.SICK)})
  p:getStats():set(S.ZOMBIE_FEVER, 100); upd(p, 3)
  local f1 = p:getStats():get(S.ZOMBIE_FEVER); upd(p, 20)
  ctx.emit({tag = "fever_reduce", reduce_state = tostring(bd:isReduceFakeInfection()), per_update = (p:getStats():get(S.ZOMBIE_FEVER) - f1) / 20, growth = bd:getInfectionGrowthRate()})
end
