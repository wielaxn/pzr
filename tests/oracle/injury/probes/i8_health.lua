-- i8: overall health weights of the parts, death, health loss rates by wound time, regeneration and what slows it, pain and the moodles
local function ov(p) local bd = p:getBodyDamage(); bd:calculateOverallHealth(); return bd:getOverallBodyHealth(), bd:getHealth() end
-- 1: weights: each part at health 0, then at 50
for _, pname in ipairs(PARTS) do
  local row = {kind = "weight", part = pname}
  for _, h in ipairs({0, 50, 90}) do
    local p = newp()
    local bd = p:getBodyDamage()
    bd:getBodyPart(BodyPartType[pname]):SetHealth(h)
    local o, g = ov(p)
    row["ov" .. h] = o; row["g" .. h] = g
  end
  ctx.emit(row)
end
-- 2: everything at 0, then update: dead?
do
  local p = newp()
  local bd = p:getBodyDamage()
  for _, pname in ipairs(PARTS) do bd:getBodyPart(BodyPartType[pname]):SetHealth(0) end
  local o, g = ov(p)
  local row = {kind = "alldead", ov = o, g = g}
  row.dead0 = p:isDead()
  for k = 1, 5 do p:update(); row["dead" .. k] = p:isDead(); row["h" .. k] = bd:getHealth() end
  ctx.emit(row)
end
-- 2b: torso and head and neck at 0 (the vital parts), others full; and head only; neck only
for _, set in ipairs({{"Head"}, {"Neck"}, {"Torso_Upper"}, {"Torso_Upper", "Torso_Lower", "Head", "Neck"}, {"Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin", "UpperLeg_L", "UpperLeg_R"}}) do
  local p = newp()
  local bd = p:getBodyDamage()
  for _, pname in ipairs(set) do bd:getBodyPart(BodyPartType[pname]):SetHealth(0) end
  local o, g = ov(p)
  local row = {kind = "vital", set = table.concat(set, "+"), ov = o}
  for k = 1, 3 do p:update(); row["dead" .. k] = p:isDead(); row["h" .. k] = bd:getHealth() end
  ctx.emit(row)
end
-- 3: general health reduced by a number: how it spreads
for _, x in ipairs({1, 10, 50, 100}) do
  local p = newp()
  local bd = p:getBodyDamage()
  bd:ReduceGeneralHealth(x)
  local o = ov(p)
  local row = {kind = "general", x = x, ov = o}
  for _, pname in ipairs({"Hand_L", "Torso_Upper", "Head", "Neck", "Foot_R", "UpperLeg_L"}) do row[pname] = bd:getBodyPart(BodyPartType[pname]):getHealth() end
  ctx.emit(row)
end
-- 4: regeneration of a part at health 50 with no wound, by multiplier, 200 updates
for _, m in ipairs({1, 4.5, 9}) do
  setm(m)
  local p = newp()
  local bd = p:getBodyDamage()
  local bp = bd:getBodyPart(BodyPartType.UpperArm_L)
  bp:SetHealth(50)
  local r = {}
  for k = 1, 200 do breathe(); p:update(); if k == 1 or k == 10 or k == 100 or k == 200 then r[#r + 1] = bp:getHealth() end end
  ctx.emit({kind = "regen", m = m, h1 = r[1], h10 = r[2], h100 = r[3], h200 = r[4], overall = bd:getOverallBodyHealth()})
end
-- 4b: what slows regeneration: set a stat or moodle driver, one update, the part-health step (m = 4.5, part at 50)
setm(4.5)
local function regen(label, prep)
  local p = newp()
  local bd = p:getBodyDamage()
  local bp = bd:getBodyPart(BodyPartType.UpperArm_L)
  bp:SetHealth(50)
  if prep then prep(p, bd) end
  local h0 = bp:getHealth()
  for _ = 1, 20 do breathe(); p:update() end
  ctx.emit({kind = "regenslow", label = label, step = (bp:getHealth() - h0) / 20, hungry = moodle(p, "HUNGRY"), thirst = moodle(p, "THIRST"), tired = moodle(p, "TIRED"), sick = moodle(p, "SICK"), endurance = moodle(p, "ENDURANCE"), panic = moodle(p, "PANIC"), drunk = moodle(p, "DRUNK"), pain = moodle(p, "PAIN"), cold = moodle(p, "HYPOTHERMIA"), stress = moodle(p, "STRESS")})
end
regen("baseline")
for _, v in ipairs({0.2, 0.3, 0.5, 0.75, 0.9}) do regen("hunger " .. v, function(p) p:getStats():set(CharacterStat.HUNGER, v) end) end
for _, v in ipairs({0.2, 0.4, 0.75, 0.9}) do regen("thirst " .. v, function(p) p:getStats():set(CharacterStat.THIRST, v) end) end
for _, v in ipairs({0.65, 0.75, 0.85, 0.95}) do regen("fatigue " .. v, function(p) p:getStats():set(CharacterStat.FATIGUE, v) end) end
for _, v in ipairs({0.3, 0.6, 0.8, 0.95}) do regen("sickness " .. v, function(p) p:getStats():set(CharacterStat.SICKNESS, v) end) end
for _, v in ipairs({20, 40, 70, 90}) do regen("panic " .. v, function(p) p:getStats():set(CharacterStat.PANIC, v) end) end
for _, v in ipairs({0.3, 0.6, 0.8, 0.95}) do regen("stress " .. v, function(p) p:getStats():set(CharacterStat.STRESS, v) end) end
for _, v in ipairs({0.1, 0.3, 0.6}) do regen("endurance " .. v, function(p) p:getStats():set(CharacterStat.ENDURANCE, v) end) end
for _, v in ipairs({20, 40, 60, 80}) do regen("drunk " .. v, function(p) p:getStats():set(CharacterStat.INTOXICATION, v) end) end
regen("bleeding wound elsewhere", function(p, bd) bd:getBodyPart(BodyPartType.Hand_R):setCut(true) end)
regen("scratch elsewhere", function(p, bd) bd:getBodyPart(BodyPartType.Hand_R):setScratched(true, false) end)
regen("fat/weight", function(p) end)
-- 5: sleeping: the character asleep (set the sleeping flag if the made player allows it)
regen("asleep", function(p) pcall(function() p:setAsleep(true) end) end)
ctx.emit({kind = "end"})
