-- t1: effects of the 97 traits that a zero-argument battery does not see (lib.lua joined first). Each trait is added alone to a fresh script-made player
-- (the trait set is a flag set, spec/sim/player-creation.md PT0). One try-wrapped section each: A calls per trait, B sleeping, C nutrition thresholds,
-- D cold progression, E smoker nicotine, F poison from food and drink, G foraging Lua, H footsteps, I hit force, K hemophobia.
do
local ctx = ...
local TR = TR
local S = CharacterStat
local gt = getGameTime()
local names = { "none" }
for _, t in ipairs(TR.traits()) do names[#names + 1] = TR.name(t) end
local function setof(name) if name == "none" then return {} end return TR.set(name) end
TR.row({kind = "t1_start", n = #names - 1})
local function sopt(name, v) local o = getSandboxOptions():getOptionByName(name) if o then o:setValue(v) end end

-- A. calls with results that depend on the trait set
local rifle, axe
TR.try("items", function() rifle = instanceItem("Base.HuntingRifle") axe = instanceItem("Base.Axe") end)
TR.setm(4.5)
TR.try("A", function()
  for _, name in ipairs(names) do
    TR.try("A:" .. name, function()
      local p = TR.give(TR.newp(false), setof(name))
      local bd = p:getBodyDamage()
      local row = {kind = "A", trait = name}
      row.grapple = TR.g(p, "calculateGrappleEffectivenessFromTraits")
      row.detect = TR.g(p, "getDetectionRange")
      row.hearmod = TR.g(p, "getHearDistanceModifier")
      row.climb = TR.g(p, "getClimbingFailChanceFloat")
      row.chop = TR.g(p, "getChopTreeSpeed")
      row.recov = TR.g(p, "getRecoveryMod")
      row.dmgdealt = TR.g(p:getCharacterTraits(), "getTraitDamageDealtReductionModifier")
      row.endloss = TR.g(p:getCharacterTraits(), "getTraitEnduranceLossModifier")
      row.weather = TR.g(p:getCharacterTraits(), "getTraitWeatherPenaltyModifier")
      row.maxw = p:getMaxWeight()
      row.wdelta = TR.g(p, "getMaxWeightDelta")
      local s = p:getStats()
      TR.try("panic", function()
        s:set(S.PANIC, 0) bd:IncreasePanic(1) row.panic1 = s:get(S.PANIC)
        s:set(S.PANIC, 0) bd:IncreasePanic(3) row.panic3 = s:get(S.PANIC)
        s:set(S.PANIC, 0) bd:IncreasePanicFloat(1.0) row.panicf = s:get(S.PANIC)
        s:set(S.PANIC, 0)
        row.panicval = bd:getPanicIncreaseValue()
      end)
      TR.try("exert", function() s:set(S.ENDURANCE, 1.0) p:exert(0.1) row.exert = 1.0 - s:get(S.ENDURANCE) end)
      TR.try("weapon", function()
        row.axespeed = axe:getSpeedMod(p)
        row.rmax = rifle:getMaxSightRange(p) row.rmin = rifle:getMinSightRange(p)
        p:setPrimaryHandItem(rifle) p:resetAimingDelay() row.aimdelay = p:getAimingDelay()
      end)
      TR.try("blur", function()
        p:updateVisionEffects()
        for _ = 1, 300 do p:updateVisionEffectTargets() end
        row.blur = p:getBlurFactor()
      end)
      TR.row(row)
    end)
  end
  -- short sighted with and without glasses
  TR.try("glasses", function()
    for _, withg in ipairs({false, true}) do
      local p = TR.give(TR.newp(false), TR.set("shortsighted"))
      if withg then local g = instanceItem("Base.Glasses_Normal") p:setWornItem(g:getBodyLocation(), g) end
      p:updateVisionEffects()
      for _ = 1, 300 do p:updateVisionEffectTargets() end
      TR.row({kind = "A2", glasses = withg, wearing = TR.g(p, "isWearingGlasses"), blur = p:getBlurFactor(), rmax = rifle:getMaxSightRange(p), rmin = rifle:getMinSightRange(p)})
    end
  end)
end)

-- B. sleeping and waking fatigue (server sleep options on, raw multiplier 4.5, 90 minute day)
TR.try("B", function()
  getServerOptions():getOptionByName("SleepAllowed"):setValue(true)
  getServerOptions():getOptionByName("SleepNeeded"):setValue(true)
  TR.setm(4.5)
  local sets = { {"none"}, {"insomniac"}, {"nightowl"}, {"needslesssleep"}, {"needsmoresleep"}, {"insomniac", "nightowl"} }
  for _, set in ipairs(sets) do
    for _, fat in ipairs({0.2, 0.5, 0.9}) do
      for _, asleep in ipairs({true, false}) do
        local p = TR.give(TR.newp(false), set[1] == "none" and {} or TR.set(unpack(set)))
        local st = p:getStats()
        st:set(S.FATIGUE, fat) st:set(S.ENDURANCE, 0.5) st:set(S.HUNGER, 0.3) st:set(S.THIRST, 0.3)
        p:setAsleep(asleep)
        p:update()
        local f1 = st:get(S.FATIGUE)
        for _ = 1, 9 do p:update() end
        TR.row({kind = "B", set = table.concat(set, "+"), fatigue0 = fat, asleep = asleep, f1 = f1, f10 = st:get(S.FATIGUE), mult = gt:getMultiplier(), endurance = st:get(S.ENDURANCE)})
      end
    end
  end
  getServerOptions():getOptionByName("SleepAllowed"):setValue(false)
  getServerOptions():getOptionByName("SleepNeeded"):setValue(false)
end)

-- C. weight gain and loss thresholds (calories needed to gain weight; the state flags after one update)
TR.try("C", function()
  TR.setm(4.5)
  local weights = {60, 70, 75, 80, 85, 90, 95, 100}
  local cals = {-1500, -800, -300, 0, 300, 500, 650, 750, 850, 950, 1050, 1250, 1500, 1750, 1850, 1950, 2300, 2900, 3500}
  for _, name in ipairs({"none", "weightgain", "weightloss"}) do
    local p = TR.give(TR.newp(false), setof(name))
    local nut = p:getNutrition()
    for _, w in ipairs(weights) do
      for _, c in ipairs(cals) do
        nut:setWeight(w) nut:setCalories(c)
        local w0 = nut:getWeight()
        p:update()
        TR.row({kind = "C", trait = name, w = w, c = c, inc = TR.g(nut, "isIncWeight"), lot = TR.g(nut, "isIncWeightLot"), dec = TR.g(nut, "isDecWeight"), dw = nut:getWeight() - w0, c1 = nut:getCalories()})
      end
    end
  end
end)

-- D. cold progression: strength after 1 and 20 updates, outdoors (worsens) and indoors rested (recovers)
TR.try("D", function()
  TR.setm(4.5)
  for _, name in ipairs({"none", "pronetoillness", "resilient", "outdoorsman"}) do
    for _, room in ipairs({false, true}) do
      local p = TR.give(TR.newp(room), setof(name))
      local bd = p:getBodyDamage()
      local st = p:getStats()
      bd:setHasACold(true) bd:setColdStrength(50) bd:setColdReduction(0)
      st:set(S.FATIGUE, 0) st:set(S.HUNGER, 0) st:set(S.THIRST, 0)
      local c0 = bd:getColdStrength()
      p:update()
      local c1 = bd:getColdStrength()
      for _ = 1, 19 do p:update() end
      TR.row({kind = "D", trait = name, room = room, c0 = c0, c1 = c1, c20 = bd:getColdStrength(), rate = bd:getColdProgressionRate(), mult = gt:getMultiplier(), has = bd:isHasACold()})
    end
  end
end)

-- E. smoker nicotine withdrawal over a long run (raw multiplier 30, two points are the s3b measurement)
TR.try("E", function()
  for _, m in ipairs({30, 4.5}) do
    TR.setm(m)
    for _, name in ipairs({"smoker", "none"}) do
      local p = TR.give(TR.newp(false), setof(name))
      local st = p:getStats()
      local marks = {100, 300, 340, 400, 700, 1000, 2000, 3000, 4000, 5000, 6000, 8000}
      local mi = 1
      for u = 1, marks[#marks] do
        p:update()
        if u == marks[mi] then
          TR.row({kind = "E", trait = name, m = m, u = u, since = TR.g(p, "getTimeSinceLastSmoke"), nic = st:get(S.NICOTINE_WITHDRAWAL), stress = st:get(S.STRESS), unhappy = st:get(S.UNHAPPINESS)})
          mi = mi + 1
        end
      end
    end
  end
end)

-- F. poison from food and drink
TR.try("F", function()
  TR.setm(4.5)
  local sets = { {"none"}, {"irongut"}, {"weakstomach"}, {"irongut", "weakstomach"} }
  for _, set in ipairs(sets) do
    local p = TR.give(TR.newp(false), set[1] == "none" and {} or TR.set(unpack(set)))
    local bd = p:getBodyDamage()
    local st = p:getStats()
    local label = table.concat(set, "+")
    local function eat(kind, makeFood, pct)
      st:set(S.POISON, 0) st:set(S.PAIN, 0) st:set(S.FOOD_SICKNESS, 0)
      local ok, f = pcall(makeFood)
      if not ok then TR.row({kind = "F", set = label, food = kind, err = tostring(f):sub(1, 120)}) return end
      local ok2, e = pcall(function() bd:JustAteFood(f, pct) end)
      TR.row({kind = "F", set = label, food = kind, pct = pct, poison = st:get(S.POISON), pain = st:get(S.PAIN), sick = st:get(S.FOOD_SICKNESS), err = (not ok2) and tostring(e):sub(1, 120) or nil})
    end
    eat("poisonpower10", function() local f = instanceItem("Base.Millipede") f:setPoisonPower(10) return f end, 1.0)
    eat("poisonpower10", function() local f = instanceItem("Base.Millipede") f:setPoisonPower(10) return f end, 0.5)
    eat("rawegg", function() return instanceItem("Base.Egg") end, 1.0)
    eat("rawbacon", function() return instanceItem("Base.Bacon") end, 1.0)
    eat("rawbacon", function() return instanceItem("Base.Bacon") end, 0.5)
    eat("bleachfood", function() return instanceItem("Base.Bleach") end, 1.0)
    -- drink: tainted water, bleach
    for _, fl in ipairs({"TaintedWater", "Bleach", "Water"}) do
      st:set(S.POISON, 0)
      local ok, e = pcall(function()
        local fc = FluidContainer.CreateContainer()
        fc:addFluid(Fluid[fl], 1.0)
        local r = p:DrinkFluid(fc, 1.0)
        return tostring(r)
      end)
      TR.row({kind = "F", set = label, food = "drink_" .. fl, poison = st:get(S.POISON), res = tostring(e):sub(1, 120)})
    end
  end
end)

-- G. foraging Lua (shared): what each trait adds to the finder's vision, weather and darkness reduction and category bonus
TR.try("G", function()
  local cats = {"Berries", "MedicinalPlants", "Firewood", "Stones", "Animals", "JunkFood", "Ammunition", "Insects", "Crops", "Medical", "Trash", "WildPlants", "Fruits", "Vegetables", "FishBait", "WildHerbs", "Mushrooms"}
  for _, name in ipairs(names) do
    TR.try("G:" .. name, function()
      local p = TR.give(TR.newp(false), setof(name))
      local row = {kind = "G", trait = name}
      row.vision = forageSystem.getTraitVisionBonus(p)
      row.weather = forageSystem.getWeatherEffectReduction(p)
      row.dark = forageSystem.getDarknessEffectReduction(p)
      local cb = {}
      for _, c in ipairs(cats) do local v = forageSystem.getCategoryBonus(p, {name = c}) if v ~= 1 then cb[#cb + 1] = c .. "=" .. v end end
      row.cats = table.concat(cb, " ")
      TR.row(row)
    end)
  end
end)

-- H. footstep sound radius by gait, room, shoes and trait (calls DoFootstepSound(gait); the sound reaches the world as a radius; half the calls make one)
TR.try("H", function()
  local cur, got = nil, nil
  Events.OnWorldSound.Add(function(x, y, z, r, v, src) if cur and src and tostring(src) == tostring(cur) then got[#got + 1] = {r = r, v = v} end end)
  local sets = { {"none"}, {"graceful"}, {"clumsy"}, {"graceful", "clumsy"} }
  local gaits = {"sneak_walk", "walk", "run", "sprint", "strafe"}
  for _, set in ipairs(sets) do
    for _, room in ipairs({false, true}) do
      for _, shoes in ipairs({false, true}) do
        local p = TR.give(TR.newp(room), set[1] == "none" and {} or TR.set(unpack(set)))
        if shoes then TR.try("shoes", function() local sh = instanceItem("Base.Shoes_Black") p:setWornItem(sh:getBodyLocation(), sh) end) end
        for _, gait in ipairs(gaits) do
          p:setSneaking(gait == "sneak_walk")
          cur, got = p, {}
          local ok, e = pcall(function() for _ = 1, 80 do p:DoFootstepSound(gait) end end)
          local hist = {}
          for _, s in ipairs(got) do hist[tostring(s.r)] = (hist[tostring(s.r)] or 0) + 1 end
          local parts = {}
          for k, v in pairs(hist) do parts[#parts + 1] = k .. ":" .. v end
          table.sort(parts)
          TR.row({kind = "H", set = table.concat(set, "+"), room = room, shoes = shoes, gait = gait, n = #got, radii = table.concat(parts, " "), err = (not ok) and tostring(e):sub(1, 100) or nil, lightfoot = p:getPerkLevel(Perks.Lightfoot)})
        end
        p:setSneaking(false)
      end
    end
  end
  cur = nil
end)

-- I. melee hit force: strong and weak against none (a made zombie, bat held, damage 0.2 and 0.3)
TR.try("I", function()
  local bat = instanceItem("Base.BaseballBat")
  for _, name in ipairs({"none", "strong", "weak", "athletic"}) do
    for _, d in ipairs({0.2, 0.3}) do
      local p = TR.give(TR.newp(false), setof(name))
      p:setPrimaryHandItem(bat)
      local z = IsoZombie.new(cell or getCell())
      z:setX(p:getX() + 1.2) z:setY(p:getY()) z:setZ(0) z:setHealth(100)
      local ok, r = pcall(function() return z:Hit(bat, p, d, false, 1.0, false) end)
      TR.row({kind = "I", trait = name, d = d, ret = ok and r or tostring(r):sub(1, 80), force = TR.g(z, "getHitForce"), stag = TR.g(z, "getStaggerTimeMod"), strength = p:getPerkLevel(Perks.Strength), hitmod = TR.g(p, "getHittingMod"), shove = TR.g(p, "getShovingMod")})
    end
  end
end)

-- K. hemophobia: stress from blood on the body, panic from bleeding wounds (one update each, same blood and wounds for the control)
TR.try("K", function()
  TR.setm(4.5)
  for _, name in ipairs({"none", "hemophobic"}) do
    local p = TR.give(TR.newp(false), setof(name))
    local bd = p:getBodyDamage()
    local st = p:getStats()
    TR.try("blood", function() for _ = 1, 6 do p:addBlood(BloodBodyPartType.Torso_Upper, false, true, true) end end)
    local blood = TR.g(p, "getTotalBlood")
    st:set(S.STRESS, 0)
    p:update()
    local s1 = st:get(S.STRESS)
    TR.row({kind = "K", trait = name, step = "blood", blood = blood, stress1 = s1, mult = gt:getMultiplier()})
    TR.try("bleed", function()
      local part = bd:getBodyPart(BodyPartType.Hand_L)
      part:setCut(true)
      bd:AddDamage(BodyPartType.Hand_L, 40)
      st:set(S.PANIC, 0)
      local nb = bd:getNumPartsBleeding()
      local health = bd:getOverallBodyHealth()
      p:update()
      TR.row({kind = "K", trait = name, step = "bleeding", bleeding = nb, health = health, panic1 = st:get(S.PANIC)})
    end)
  end
end)

TR.row({kind = "t1_end"})
end
