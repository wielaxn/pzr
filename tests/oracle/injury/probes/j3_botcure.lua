-- j3: what changes the zombie infection of the connected bot's own character (the world updates it). The world clock is moved by the script:
-- the infection statistic follows the clock, so a sample takes a few server updates. The bot is never taken above 80 percent.
local function setclock(age)
  local n = math.floor(age / 24)
  local h = age - 24 * n + 7
  if h >= 24 then h = h - 24 end
  gt:setNightsSurvived(n); gt:setTimeOfDay(h)
end
local function mort(v) opt("ZombieLore.Mortality", v) end
local b = bot
local bd = b:getBodyDamage()
local function give(full) local it = instanceItem(full); b:getInventory():AddItem(it); return it end
local function rd(label, extra)
  local row = {kind = "bj", label = label, dead = b:isDead(), inf = stat(b, "ZOMBIE_INFECTION"), fever = stat(b, "ZOMBIE_FEVER"), sick = stat(b, "SICKNESS"), sickm = moodle(b, "SICK"), zombm = moodle(b, "ZOMBIE"), infected = bd:IsInfected(), dur = bd:getInfectionMortalityDuration(), itime = bd:getInfectionTime(), grow = bd:getInfectionGrowthRate(), rip = b:getReduceInfectionPower(), age = gt:getWorldAgeHours(), health = bd:getHealth(), apparent = bd:getApparentInfectionLevel(), fake = bd:IsFakeInfected()}
  if extra then for k, v in pairs(extra) do row[k] = v end end
  ctx.emit(row)
  return row
end
-- reset the bot: no infection, full health, no treatments
local function reset()
  bd:setInfected(false)
  bd:RestoreToFullHealth()
  b:setReduceInfectionPower(0)
  ctx.tick(3)
end
-- start an infection (by the flag, or by a bite on a part), advance the clock by frac of the drawn duration in `steps` steps, reading
local function advance(label, from, to, steps, dur, base)
  for k = 1, steps do
    local fr = from + (to - from) * k / steps
    setclock(base + fr * dur)
    ctx.tick(1)
    local r = rd(label, {frac = fr, pred = 100 * (gt:getWorldAgeHours() - bd:getInfectionTime()) / dur})
    if b:isDead() then return false end
  end
  return true
end
local function sample(label, treat, how, opt5)
  mort(opt5 or 5)
  reset()
  local base = gt:getWorldAgeHours()
  if how == "bite" then bd:getBodyPart(BodyPartType.Torso_Upper):SetBitten(true) else bd:setInfected(true) end
  ctx.tick(3)
  local dur = bd:getInfectionMortalityDuration()
  rd(label .. " start", {frac = 0})
  if not advance(label .. " pre", 0, 0.25, 4, dur, base) then return end
  if treat then
    local ok, e = pcall(treat)
    ctx.tick(2)
    rd(label .. " treated", {ok = ok, err = (not ok) and tostring(e) or nil})
  end
  advance(label .. " post", 0.25, 0.75, 8, dur, base)
end
do
  local a0, msum = gt:getWorldAgeHours(), 0
  for k = 1, 150 do ctx.tick(1); msum = msum + gt:getMultiplier() end
  ctx.emit({kind = "clockrate", ticks = 150, msum = msum, hours = gt:getWorldAgeHours() - a0, mpd = gt:getMinutesPerDay(), mult = gt:getMultiplier(), tmult = gt:getTrueMultiplier()})
end
ctx.emit({kind = "bj0", health = bd:getHealth(), dead = b:isDead(), rip = b:getReduceInfectionPower(), grow = bd:getInfectionGrowthRate(), x = bot:getX(), y = bot:getY()})
sample("control a", nil)
sample("control b", nil)
sample("rip 50 set", function() b:setReduceInfectionPower(50) end)
sample("growth rate 0.5", function() bd:setInfectionGrowthRate(0.5) end)
sample("growth rate 0", function() bd:setInfectionGrowthRate(0) end)
sample("antibiotics item carried", function() give("Base.Antibiotics") end)
sample("antibiotics taken (action a)", function()
  local it = give("Base.Antibiotics")
  local a = ISTakePillAction:new(b, it, 100); a:complete()
end)
sample("marigold eaten (action)", function()
  local it = give("Base.Marigold")
  local a = ISEatFoodAction:new(b, it, 1); a:complete()
end)
-- the bite on a part: infected through the wound; treat the wound
sample("bite control", nil, "bite")
sample("bite + clean bandage", function() bd:getBodyPart(BodyPartType.Torso_Upper):setBandaged(true, 4, false, "Bandage") end, "bite")
sample("bite + dirty bandage", function() bd:getBodyPart(BodyPartType.Torso_Upper):setBandaged(true, 0, false, "Bandage") end, "bite")
sample("bite + alcohol bandage", function() bd:getBodyPart(BodyPartType.Torso_Upper):setBandaged(true, 4, true, "Bandage") end, "bite")
sample("bite + alcohol 4", function() bd:getBodyPart(BodyPartType.Torso_Upper):setAlcoholLevel(4) end, "bite")
sample("bite + disinfect action", function() local bp = bd:getBodyPart(BodyPartType.Torso_Upper); ISDisinfect:new(b, b, give("Base.AlcoholWipes"), bp):complete() end, "bite")
sample("bite + stitches", function() local bp = bd:getBodyPart(BodyPartType.Torso_Upper); ISStitch:new(b, b, give("Base.SutureNeedle"), bp, true):complete() end, "bite")
sample("bite + part infection off", function() bd:getBodyPart(BodyPartType.Torso_Upper):SetInfected(false) end, "bite")
sample("bite + part bite off", function() local bp = bd:getBodyPart(BodyPartType.Torso_Upper); bp:SetBitten(false) end, "bite")
sample("bite + health restored", function() bd:RestoreToFullHealth() end, "bite")
sample("bite + body infected off then on", function() bd:setInfected(false); bd:setInfected(true) end, "bite")
-- traits on the bot's own character
for _, tr in ipairs({"RESILIENT", "PRONE_TO_ILLNESS", "THICK_SKINNED", "THIN_SKINNED", "FAST_HEALER", "SLOW_HEALER"}) do
  sample("trait " .. tr, function() b:getCharacterTraits():add(CharacterTrait[tr]) end)
  pcall(function() b:getCharacterTraits():remove(CharacterTrait[tr]) end)
end
-- mortality options 3 and 4 (short): the same linear course, no treatment (mortality 4 is hours)
sample("option 4 control", nil, nil, 4)
reset()
-- wound infection on the bot's own character: cuts on eight outer parts, flags read every ten server updates for 1500 updates
do
  reset()
  mort(1)
  local parts = {"Hand_L", "Hand_R", "Foot_L", "Foot_R", "LowerLeg_L", "LowerLeg_R", "ForeArm_L", "ForeArm_R"}
  for _, pn in ipairs(parts) do bd:getBodyPart(BodyPartType[pn]):setCut(true) end
  local first = {}
  for k = 1, 1500 do
    ctx.tick(1)
    if k % 10 == 0 or k == 1 then
      for _, pn in ipairs(parts) do
        if not first[pn] and bd:getBodyPart(BodyPartType[pn]):isInfectedWound() then first[pn] = k end
      end
    end
    if b:isDead() then break end
  end
  local t = {}
  for _, pn in ipairs(parts) do t[#t + 1] = pn .. "=" .. tostring(first[pn] or -1) end
  local lv = {}
  for _, pn in ipairs(parts) do lv[#lv + 1] = string.format("%.5f", bd:getBodyPart(BodyPartType[pn]):getWoundInfectionLevel()) end
  ctx.emit({kind = "botwound", first = table.concat(t, " "), lvl = table.concat(lv, " "), dead = b:isDead(), health = bd:getHealth()})
  bd:RestoreToFullHealth()
end

-- the effect of a wound infection on the bot's own character (the world and its hooks run it): a clean-bandaged cut on Hand_L with the flag and level 10,
-- the clock moved by half an hour per server update for 100 updates (50 game hours); then the same with the sandbox factor 10 and with no wound
do
  local function wi(label, factor, level)
    reset()
    mort(1)
    opt("WoundInfectionFactor", factor)
    local bp = bd:getBodyPart(BodyPartType.Hand_L)
    if level then
      bp:setCut(true); bp:setBandaged(true, 1000, false, "Bandage")
      bp:setInfectedWound(true); bp:setWoundInfectionLevel(level)
    end
    local base = gt:getWorldAgeHours()
    local rows = {}
    for k = 0, 100 do
      if k > 0 then setclock(base + 0.5 * k); ctx.tick(1) end
      if k % 20 == 0 then
        rows[#rows + 1] = string.format("%d:lvl=%.3f sick=%.4f temp=%.2f fever=%.3f pain=%.2f h=%.2f ov=%.2f hand=%.2f gen=%.2f", k, bp:getWoundInfectionLevel(), stat(b, "SICKNESS"), stat(b, "TEMPERATURE"), stat(b, "ZOMBIE_FEVER"), stat(b, "PAIN"), bd:getHealth(), bd:getOverallBodyHealth(), bp:getHealth(), bd:getGeneralWoundInfectionLevel())
      end
      if b:isDead() then rows[#rows + 1] = "dead at " .. k break end
    end
    ctx.emit({kind = "botwi", label = label, factor = factor, rows = table.concat(rows, " | ")})
  end
  wi("no wound, factor 1", 1, nil)
  wi("infected level 10, factor 1", 1, 10)
  wi("infected level 10, factor 10", 10, 10)
  wi("infected level 3, factor 10", 10, 3)
  opt("WoundInfectionFactor", 1)
  reset()
end
