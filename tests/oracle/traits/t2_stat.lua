-- t2: statistical trait effects whose roll is made by the engine (lib.lua joined first): wound chance of a frontal zombie attack (Thick/Thin Skinned),
-- fall damage by weight trait (DoLand with a load), spoiled-food illness draw (Iron Gut, Weak Stomach), zombie-infection mortality duration (Resilient, Prone to Illness),
-- firearm jam clearing (Dextrous, All Thumbs).
do
local ctx = ...
local TR = TR
local S = CharacterStat
local function setof(list) return TR.set(unpack(list)) end
TR.row({kind = "t2_start"})
TR.setm(4.5)

-- W. frontal attack: chance that the attack leaves a wound (bitten, cut, scratched or deep-wounded part) on the part asked (upper torso)
local function wounded(bd)
  for j = 0, 16 do
    local bp = bd:getBodyPart(BodyPartType.FromIndex(j))
    if bp:bitten() or bp:isCut() or bp:scratched() or bp:isDeepWounded() then return true end
  end
  return false
end
TR.try("W", function()
  local idx = BodyPartType.ToIndex(BodyPartType.Torso_Upper)
  local N = 6000
  for _, name in ipairs({"none", "thickskinned", "thinskinned"}) do
    local p = TR.give(TR.newp(false), name == "none" and {} or TR.set(name))
    local bd = p:getBodyDamage()
    local z = IsoZombie.new(getCell())
    z:setX(p:getX() + 1.5) z:setY(p:getY()) z:setZ(0)
    TR.try("face", function() p:faceThisObject(z) end)
    local side = TR.g(p, "testDotSide", z)
    local wounds = 0
    for i = 1, N do
      bd:RestoreToFullHealth()
      pcall(function() bd:AddRandomDamageFromZombie(z, "", idx) end)
      if wounded(bd) then wounds = wounds + 1 end
    end
    TR.row({kind = "W", trait = name, side = side, N = N, wounds = wounds, weaponlevel = TR.g(p, "getWeaponLevel"), melee = TR.g(p, "getMeleeCombatMod"), attackers = TR.g(p, "getSurroundingAttackingZombies")})
  end
  -- from behind (control): the base chance is below 0, every attack wounds
  local p = TR.newp(false)
  local bd = p:getBodyDamage()
  local z = IsoZombie.new(getCell())
  z:setX(p:getX() - 1.5) z:setY(p:getY()) z:setZ(0)
  TR.try("face", function() p:setDir(IsoDirections.E) p:setForwardDirection(Vector2.new(1, 0)) end)
  local wounds = 0
  for i = 1, 1000 do bd:RestoreToFullHealth() pcall(function() bd:AddRandomDamageFromZombie(z, "", idx) end) if wounded(bd) then wounds = wounds + 1 end end
  TR.row({kind = "W", trait = "none", side = TR.g(p, "testDotSide", z), N = 1000, wounds = wounds})
end)

-- F. fall landing with a load: health lost and injuries by speed and weight trait
TR.try("F", function()
  local sets = { {}, {"obese"}, {"overweight"}, {"veryunderweight"}, {"emaciated"}, {"underweight"} }
  local labels = { "none", "obese", "overweight", "very underweight", "emaciated", "underweight" }
  local names = { "none", "obese", "overweight", "very underweight", "emaciated", "underweight" }
  local N = 250
  for si, set in ipairs(sets) do
    for _, speed in ipairs({2.0, 2.5, 3.0}) do
      local p = TR.give(TR.newp(false), #set == 0 and {} or TR.set(names[si]))
      local inv = p:getInventory()
      local k = 0
      while inv:getCapacityWeight() < 0.25 * p:getMaxWeight() and k < 80 do inv:AddItem("Base.Axe") k = k + 1 end
      local bd = p:getBodyDamage()
      local sum, sum2, n, fr, dw, stiff, dead, errs, zero = 0, 0, 0, 0, 0, 0, 0, 0, 0
      for i = 1, N do
        bd:RestoreToFullHealth()
        if p:isDead() then p = TR.give(TR.newp(false), #set == 0 and {} or TR.set(names[si])) bd = p:getBodyDamage() inv = p:getInventory() k = 0 while inv:getCapacityWeight() < 0.25 * p:getMaxWeight() and k < 80 do inv:AddItem("Base.Axe") k = k + 1 end end
        local before = bd:getOverallBodyHealth()
        local ok = pcall(function() p:DoLand(speed) end)
        if not ok then errs = errs + 1 else
          local loss = before - bd:getOverallBodyHealth()
          sum = sum + loss sum2 = sum2 + loss * loss n = n + 1
          if loss <= 0 then zero = zero + 1 end
          for j = 0, 16 do
            local part = bd:getBodyPart(BodyPartType.FromIndex(j))
            if part:getFractureTime() > 0 then fr = fr + 1 end
            if part:isDeepWounded() then dw = dw + 1 end
            if part:getStiffness() >= 100 then stiff = stiff + 1 end
          end
          if p:isDead() then dead = dead + 1 end
        end
      end
      TR.row({kind = "F", trait = labels[si], speed = speed, n = n, mean = n > 0 and sum / n or 0, sd = n > 0 and math.sqrt(math.max(0, sum2 / n - (sum / n) ^ 2)) or 0, zero = zero, fractures = fr, deep = dw, stiff = stiff, dead = dead, errs = errs,
        ratio = inv:getCapacityWeight() / inv:getMaxWeight(), maxw = inv:getMaxWeight()})
    end
  end
end)

-- S. spoiled food: chance of the heavy poison draw by trait (one apple past its off age, 3000 meals each)
TR.try("S", function()
  for _, name in ipairs({"none", "irongut", "weakstomach"}) do
    local p = TR.give(TR.newp(false), name == "none" and {} or TR.set(name))
    local bd = p:getBodyDamage()
    local st = p:getStats()
    local f = instanceItem("Base.Apple")
    local gap = f:getOffAgeMax() - f:getOffAge()
    local offness = math.min(5, gap * 0.4)
    f:setAge(f:getOffAgeMax() + offness)
    local heavy, light, none = 0, 0, 0
    local hung = f:getHungChange()
    local pmin = 1e9
    for i = 1, 3000 do
      st:set(S.POISON, 0)
      bd:JustAteFood(f, 1.0)
      local v = st:get(S.POISON)
      if v <= 0 then none = none + 1 elseif v > 3.5 * math.abs(hung * 10) then heavy = heavy + 1 else light = light + 1 end
    end
    TR.row({kind = "S", trait = name, N = 3000, heavy = heavy, light = light, none = none, offAge = f:getOffAge(), offAgeMax = f:getOffAgeMax(), age = f:getAge(), hung = hung, offness = offness})
  end
end)

-- M. infection mortality duration (sandbox ZombieLore.Mortality 4: 3 to 12 hours, scaled by trait) and 5 (2 to 3 days)
TR.try("M", function()
  for _, opt in ipairs({4, 5}) do
    local o = getSandboxOptions():getOptionByName("ZombieLore.Mortality")
    o:setValue(opt)
    for _, name in ipairs({"none", "resilient", "pronetoillness"}) do
      local p = TR.give(TR.newp(false), name == "none" and {} or TR.set(name))
      local bd = p:getBodyDamage()
      local sum, lo, hi, N = 0, 1e9, -1e9, 3000
      for _ = 1, N do local v = bd:pickMortalityDuration() sum = sum + v if v < lo then lo = v end if v > hi then hi = v end end
      TR.row({kind = "M", option = opt, trait = name, N = N, mean = sum / N, min = lo, max = hi})
    end
    o:setValue(4)
  end
end)

-- J. clearing a firearm jam: chance by trait (full condition, no Aiming, no moodle)
TR.try("J", function()
  for _, name in ipairs({"none", "dextrous", "allthumbs"}) do
    local p = TR.give(TR.newp(false), name == "none" and {} or TR.set(name))
    local gun = instanceItem("Base.Pistol")
    local ok0, e0 = pcall(function() p:setPrimaryHandItem(gun) end)
    local cleared, N = 0, 8000
    local ret = nil
    for i = 1, N do
      gun:setJammed(true)
      local ok, r = pcall(function() return gun:checkUnJam(p) end)
      ret = r
      if not gun:isJammed() then cleared = cleared + 1 end
    end
    TR.row({kind = "J", trait = name, N = N, cleared = cleared, cond = gun:getCondition(), condmax = gun:getConditionMax(), ret = tostring(ret)})
  end
end)

-- K2. hemophobia: stress from blood (twenty updates, stress started at 0.5 so the per-update fall does not clamp) and panic from a bleeding wound with health below 100
TR.try("K2", function()
  for _, name in ipairs({"none", "hemophobic"}) do
    local p = TR.give(TR.newp(false), name == "none" and {} or TR.set(name))
    local bd = p:getBodyDamage()
    local st = p:getStats()
    TR.try("blood", function() for _ = 1, 12 do p:addBlood(BloodBodyPartType.Torso_Upper, false, true, true) p:addBlood(BloodBodyPartType.Torso_Lower, false, true, true) end end)
    local blood = TR.g(p, "getTotalBlood")
    st:set(S.STRESS, 0.5)
    p:update()
    local s1 = st:get(S.STRESS)
    for _ = 1, 19 do p:update() end
    TR.row({kind = "K2", trait = name, step = "blood", blood = blood, stress1 = s1, stress20 = st:get(S.STRESS), mult = getGameTime():getMultiplier(), dmpd = getGameTime():getDeltaMinutesPerDay()})
    local q = TR.give(TR.newp(false), name == "none" and {} or TR.set(name))
    local qb = q:getBodyDamage()
    local qs = q:getStats()
    TR.try("bleed", function()
      local part = qb:getBodyPart(BodyPartType.Hand_L)
      part:setCut(true)
      qb:AddDamage(BodyPartType.Hand_L, 60)
      q:update()
      qs:set(S.PANIC, 50)
      local nb, health = qb:getNumPartsBleeding(), qb:getOverallBodyHealth()
      q:update()
      TR.row({kind = "K2", trait = name, step = "bleeding", bleeding = nb, health = health, panic1 = qs:get(S.PANIC) - 50, thirty = getGameTime():getThirtyFPSMultiplier()})
    end)
  end
end)

-- V. vehicle hit on a character (a parked car, sandbox DamageToPlayerFromHitByACar 3): health lost by Fast and Slow Healer
local veh
for k = 0, 40 do
  local bot = TR.bot
  local sq = getCell():getGridSquare(math.floor(bot:getX()) + 4 + 3 * (k % 8), math.floor(bot:getY()) + 3 * math.floor(k / 8), 0)
  if sq then
    local ok, v = pcall(function() return addVehicleDebug("Base.CarNormal", IsoDirections.N, nil, sq) end)
    if ok and v and v:getMass() > 0 then veh = v break end
  end
end
ctx.tick(2)
TR.try("V", function()
  local o = getSandboxOptions():getOptionByName("DamageToPlayerFromHitByACar")
  local keep = o:getValue()
  o:setValue(3)
  if veh then
    for _, name in ipairs({"none", "fasthealer", "slowhealer"}) do
      for _, sp in ipairs({5, 10}) do
        local sum, sum2, n = 0, 0, 0
        local p = TR.give(TR.newp(false), name == "none" and {} or TR.set(name))
        local bd = p:getBodyDamage()
        for i = 1, 200 do
          bd:RestoreToFullHealth()
          local ok = pcall(function() p:onHitByVehicleApplyDamage(veh, sp) end)
          local loss = 100 - bd:getHealth()
          if ok then sum = sum + loss sum2 = sum2 + loss * loss n = n + 1 end
        end
        TR.row({kind = "V", trait = name, speed = sp, n = n, mean = sum / math.max(n, 1), sd = math.sqrt(math.max(0, sum2 / math.max(n, 1) - (sum / math.max(n, 1)) ^ 2))})
      end
    end
  else
    TR.row({kind = "V", err = "no vehicle"})
  end
  o:setValue(keep)
end)

-- AIM. how fast the aiming delay runs down (one update, aiming flag on): Marksman; FX. whether Fitness experience can still be added by weight trait and Fitness level
TR.try("AIM", function()
  for _, name in ipairs({"none", "marksman"}) do
    local p = TR.give(TR.newp(false), name == "none" and {} or TR.set(name))
    local gun = instanceItem("Base.HuntingRifle")
    p:setPrimaryHandItem(gun)
    p:resetAimingDelay()
    local d0 = p:getAimingDelay()
    local ok, e = pcall(function() p:setIsAiming(true) end)
    p:updateAimingDelay()
    TR.row({kind = "AIM", trait = name, d0 = d0, d1 = p:getAimingDelay(), aiming = TR.g(p, "isAiming"), recoil = TR.g(p, "getRecoilDelay"), mult = getGameTime():getMultiplier(), err = (not ok) and tostring(e):sub(1, 80) or nil})
  end
end)
TR.try("FX", function()
  for _, name in ipairs({"none", "underweight", "overweight", "obese", "very underweight", "emaciated"}) do
    for _, lvl in ipairs({5, 6, 8, 9, 10}) do
      local p = TR.give(TR.newp(false), name == "none" and {} or TR.set(name))
      p:setPerkLevelDebug(Perks.Fitness, lvl)
      TR.row({kind = "FX", trait = name, fitness = lvl, can = TR.g(p:getNutrition(), "canAddFitnessXp"), trouble = TR.g(p:getNutrition(), "characterHaveWeightTrouble")})
    end
  end
end)

TR.row({kind = "t2_end"})
end
