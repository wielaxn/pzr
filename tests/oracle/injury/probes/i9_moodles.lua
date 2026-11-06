-- i9: the injury moodles: Pain against part pain, Injured against part health, Bleeding against bleeding parts; one update at raw 4.5
setm(4.5)
-- pain: one part
for _, pname in ipairs({"Hand_L", "Torso_Upper", "Head"}) do
  for v = 0, 120, 4 do
    breathe()
    local p = newp()
    local bd = p:getBodyDamage()
    bd:getBodyPart(BodyPartType[pname]):setAdditionalPain(v)
    p:update()
    ctx.emit({kind = "pain", part = pname, v = v, pain = stat(p, "PAIN"), lvl = moodle(p, "PAIN"), part_pain = bd:getBodyPart(BodyPartType[pname]):getPain()})
  end
end
-- pain: several parts at the same added pain
for _, k in ipairs({2, 4, 8, 17}) do
  for _, v in ipairs({10, 30, 60}) do
    local p = newp()
    local bd = p:getBodyDamage()
    for i = 1, k do bd:getBodyPart(BodyPartType[PARTS[i]]):setAdditionalPain(v) end
    p:update()
    ctx.emit({kind = "painmany", k = k, v = v, pain = stat(p, "PAIN"), lvl = moodle(p, "PAIN")})
  end
end
-- injured: part health
for _, pname in ipairs({"Torso_Upper", "Head", "Hand_L", "Neck"}) do
  for h = 100, 0, -5 do
    breathe()
    local p = newp()
    local bd = p:getBodyDamage()
    bd:getBodyPart(BodyPartType[pname]):SetHealth(h)
    p:update()
    ctx.emit({kind = "injured", part = pname, h = h, overall = bd:getOverallBodyHealth(), lvl = moodle(p, "INJURED"), general = bd:getHealth()})
  end
end
-- bleeding: n parts with the bleeding flag and a bleeding time
for _, bt in ipairs({0.5, 2, 6, 12}) do
  for k = 0, 8 do
    local p = newp()
    local bd = p:getBodyDamage()
    for i = 1, k do local bp = bd:getBodyPart(BodyPartType[PARTS[i]]); bp:setBleeding(true); bp:setBleedingTime(bt) end
    p:update()
    ctx.emit({kind = "bleeding", bt = bt, k = k, lvl = moodle(p, "BLEEDING"), nbleed = bd:getNumPartsBleeding(), health = bd:getHealth()})
  end
end
ctx.emit({kind = "end"})
