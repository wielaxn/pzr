-- i17: regeneration of a healthy part (UpperArm_L at 50) per update: by raw multiplier, day length, and what is wrong with the body
local DEF = gt:getMinutesPerDay()
local function regen(label, m, mpd, prep, part)
  gt:setMinutesPerDay(mpd); setm(m)
  local p = newp()
  local bd = p:getBodyDamage()
  local bp = bd:getBodyPart(BodyPartType[part or "UpperArm_L"])
  bp:SetHealth(50)
  if prep then prep(p, bd, bp) end
  local h0, g0 = bp:getHealth(), bd:getHealth()
  local first
  for k = 1, 10 do breathe(); p:update(); if k == 1 then first = bp:getHealth() - h0 end end
  ctx.emit({kind = "regen2", label = label, m = m, mpd = mpd, part = part or "UpperArm_L", step1 = first, step = (bp:getHealth() - h0) / 10, dG = (bd:getHealth() - g0) / 10, hungry = moodle(p, "HUNGRY"), thirst = moodle(p, "THIRST"), sick = moodle(p, "SICK"), mood_inj = moodle(p, "INJURED")})
  gt:setMinutesPerDay(DEF)
end
for _, mpd in ipairs({90, 60, 30}) do
  for _, m in ipairs({1, 4.5, 9}) do regen("baseline", m, mpd) end
end
local function stat_prep(name, v) return function(p) p:getStats():set(CharacterStat[name], v) end end
for _, m in ipairs({1, 4.5}) do
  for _, mpd in ipairs({90, 30}) do
    for _, v in ipairs({0.15, 0.25, 0.26, 0.45, 0.46, 0.7, 0.71}) do regen("hunger " .. v, m, mpd, stat_prep("HUNGER", v)) end
    for _, v in ipairs({0.12, 0.25, 0.26, 0.7, 0.71, 0.84, 0.85}) do regen("thirst " .. v, m, mpd, stat_prep("THIRST", v)) end
  end
end
for _, v in ipairs({0.24, 0.26, 0.5, 0.51, 0.74, 0.76, 0.89, 0.91, 0.99}) do regen("sickness " .. v, 4.5, 90, stat_prep("SICKNESS", v)) end
regen("hunger 0.8 thirst 0.9", 4.5, 90, function(p) p:getStats():set(CharacterStat.HUNGER, 0.8); p:getStats():set(CharacterStat.THIRST, 0.9) end)
regen("hunger 0.5 thirst 0.75", 4.5, 90, function(p) p:getStats():set(CharacterStat.HUNGER, 0.5); p:getStats():set(CharacterStat.THIRST, 0.75) end)
for _, part in ipairs({"Hand_L", "Head", "Neck", "Torso_Upper", "Foot_L"}) do regen("baseline part", 4.5, 90, nil, part) end
-- wounds elsewhere: kind and size
for _, k in ipairs({"scratch", "cut", "deep", "bite", "burn", "fracture", "bullet", "glass", "stitched", "bandaged cut"}) do
  regen("elsewhere " .. k, 4.5, 90, function(p, bd)
    local w = bd:getBodyPart(BodyPartType.Hand_R)
    if k == "scratch" then w:setScratched(true, false) elseif k == "cut" then w:setCut(true) elseif k == "deep" then w:generateDeepWound()
    elseif k == "bite" then w:SetBitten(true) elseif k == "burn" then w:setBurned() elseif k == "fracture" then w:generateFracture(30)
    elseif k == "bullet" then w:damageFromFirearm(10) elseif k == "glass" then w:setHaveGlass(true)
    elseif k == "stitched" then w:setCut(true); w:setStitched(true) elseif k == "bandaged cut" then w:setCut(true); w:setBandaged(true, 4, false, "Bandage") end
  end)
end
for _, n in ipairs({1, 2, 3, 5}) do
  regen("n scratches " .. n, 4.5, 90, function(p, bd) for i = 1, n do bd:getBodyPart(BodyPartType[PARTS[i]]):setScratched(true, false) end end)
end
regen("infected body", 4.5, 90, function(p, bd) bd:setInfected(true) end)
regen("asleep", 4.5, 90, function(p) p:setAsleep(true) end)
ctx.emit({kind = "end"})
