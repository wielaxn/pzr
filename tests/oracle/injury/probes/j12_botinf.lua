-- j12: what changes the zombie infection of the connected bot's own character (the world updates it). The infection follows the game time the server updates add,
-- so the raw multiplier is raised to 1000 (one server update then adds about 0.09 game hours); the bot is fed every update so hunger and thirst do not interfere.
local function mort(v) opt("ZombieLore.Mortality", v) end
local b = bot
local bd = b:getBodyDamage()
local MULT = 1000
local function give(full) local it = instanceItem(full); b:getInventory():AddItem(it); return it end
local function feed()
  local s = b:getStats()
  s:set(CharacterStat.HUNGER, 0); s:set(CharacterStat.THIRST, 0); s:set(CharacterStat.FATIGUE, 0)
end
local function tick1() feed(); ctx.tick(1) end
local function reset()
  setm(4.5)
  bd:setInfected(false)
  bd:RestoreToFullHealth()
  b:setReduceInfectionPower(0)
  for k = 1, 3 do tick1() end
end
-- the game time per update, measured once
do
  setm(MULT)
  local a0, msum = gt:getWorldAgeHours(), 0
  for k = 1, 20 do tick1(); msum = msum + gt:getMultiplier() end
  ctx.emit({kind = "clockrate", ticks = 20, msum = msum, hours = gt:getWorldAgeHours() - a0, mpd = gt:getMinutesPerDay()})
  setm(4.5)
end
local function sample(label, treat, how, at, upto)
  mort(4)
  reset()
  if how == "bite" then bd:getBodyPart(BodyPartType.Hand_L):SetBitten(true) else bd:setInfected(true) end
  for k = 1, 2 do tick1() end
  local dur = bd:getInfectionMortalityDuration()
  setm(MULT)
  local series, treated, tpos = {}, false, nil
  local ok, err = true, nil
  for k = 1, 400 do
    tick1()
    local inf = stat(b, "ZOMBIE_INFECTION")
    series[#series + 1] = string.format("%.1f", inf)
    if not treated and inf >= (at or 20) and treat then
      setm(4.5)
      ok, err = pcall(treat)
      tick1(); tick1()
      setm(MULT)
      treated = true; tpos = #series
    end
    if inf >= (upto or 70) or b:isDead() then break end
  end
  setm(4.5)
  ctx.emit({kind = "bj2", label = label, dur = dur, mortality = 4, treated_at = tpos, ok = ok, err = (not ok) and tostring(err) or nil, rip = b:getReduceInfectionPower(), dead = b:isDead(), sick = stat(b, "SICKNESS"), temp = stat(b, "TEMPERATURE"), fever = stat(b, "ZOMBIE_FEVER"), zombm = moodle(b, "ZOMBIE"), sickm = moodle(b, "SICK"), series = table.concat(series, " ")})
end
sample("control a", nil)
sample("control b", nil)
sample("rip 50 set", function() b:setReduceInfectionPower(50) end)
sample("growth rate 0.5", function() bd:setInfectionGrowthRate(0.5) end)
sample("antibiotics eaten", function() local it = give("Base.Antibiotics"); ISEatFoodAction:new(b, it, 1):complete() end)
sample("antibiotics pill action", function() local it = give("Base.Antibiotics"); ISTakePillAction:new(b, it, 100):complete() end)
sample("marigold eaten", function() local it = give("Base.Marigold"); ISEatFoodAction:new(b, it, 1):complete() end)
for _, tr in ipairs({"RESILIENT", "PRONE_TO_ILLNESS", "THICK_SKINNED", "THIN_SKINNED"}) do
  sample("trait " .. tr, function() b:getCharacterTraits():add(CharacterTrait[tr]) end)
  pcall(function() b:getCharacterTraits():remove(CharacterTrait[tr]) end)
end
-- the effect of a wound infection on the world-updated character: clean-bandaged cut on Hand_L, flag and level 10, 150 updates at multiplier 1000 (about 14 game hours)
local function wi(label, factor, level)
  mort(1)
  reset()
  opt("WoundInfectionFactor", factor)
  local bp = bd:getBodyPart(BodyPartType.Hand_L)
  if level then bp:setCut(true); bp:setBandaged(true, 1000000, false, "Bandage"); bp:setInfectedWound(true); bp:setWoundInfectionLevel(level) end
  setm(MULT)
  local rows = {}
  for k = 0, 150 do
    if k > 0 then tick1() end
    if k % 25 == 0 then rows[#rows + 1] = string.format("%d:lvl=%.3f sick=%.4f/%s temp=%.2f fever=%.3f pain=%.2f h=%.2f hand=%.2f gen=%.1f", k, bp:getWoundInfectionLevel(), stat(b, "SICKNESS"), moodle(b, "SICK"), stat(b, "TEMPERATURE"), stat(b, "ZOMBIE_FEVER"), stat(b, "PAIN"), bd:getHealth(), bp:getHealth(), bd:getGeneralWoundInfectionLevel()) end
    if b:isDead() then rows[#rows + 1] = "dead at " .. k break end
  end
  setm(4.5)
  ctx.emit({kind = "botwi", label = label, factor = factor, rows = table.concat(rows, " | ")})
end
wi("no wound", 1, nil)
wi("level 10, factor 1", 1, 10)
wi("level 10, factor 10", 10, 10)
opt("WoundInfectionFactor", 1)
reset()
sample("bite control", nil, "bite", 12, 50)
sample("bite + clean bandage", function() bd:getBodyPart(BodyPartType.Hand_L):setBandaged(true, 1000, false, "Bandage") end, "bite", 12, 50)
sample("bite + dirty bandage", function() bd:getBodyPart(BodyPartType.Hand_L):setBandaged(true, 0, false, "Bandage") end, "bite", 12, 50)
sample("bite + alcohol 4", function() bd:getBodyPart(BodyPartType.Hand_L):setAlcoholLevel(4) end, "bite", 12, 50)
sample("bite + alcohol bandage", function() bd:getBodyPart(BodyPartType.Hand_L):setBandaged(true, 1000, true, "Bandage") end, "bite", 12, 50)
sample("bite + stitches", function() ISStitch:new(b, b, give("Base.SutureNeedle"), bd:getBodyPart(BodyPartType.Hand_L), true):complete() end, "bite", 12, 50)
sample("bite + part cleared", function() bd:getBodyPart(BodyPartType.Hand_L):SetInfected(false) end, "bite", 12, 50)
sample("bite + body cleared and reinfected", function() bd:setInfected(false); bd:setInfected(true) end, "bite", 12, 50)
