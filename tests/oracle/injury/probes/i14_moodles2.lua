-- i14: the Injured moodle against body health over updates (it lags), the Pain statistic and moodle over updates
setm(4.5)
local DEF_MPD = gt:getMinutesPerDay()
-- A: lower the whole body health by x, then update 40 times
for _, x in ipairs({5, 15, 22, 25, 35, 45, 55, 60, 65, 75, 85, 95}) do
  local p = newp()
  local bd = p:getBodyDamage()
  bd:ReduceGeneralHealth(x)
  local row = {kind = "inj_lag", x = x, lv = {}, ov = {}}
  for k = 1, 40 do
    breathe(); p:update()
    row.lv[#row.lv + 1] = moodle(p, "INJURED")
    if k == 1 or k == 40 then row.ov[#row.ov + 1] = bd:getHealth() end
  end
  row.lv = table.concat(row.lv, "")
  ctx.emit(row)
end
-- B: pain statistic over updates for added pain on one part and on all parts
local function paincase(label, setup, m, n)
  setm(m)
  local p = newp()
  local bd = p:getBodyDamage()
  setup(bd)
  local row = {kind = "pain_course", label = label, m = m, ps = {}, lv = {}}
  for k = 1, n do
    breathe(); p:update()
    if k == 1 or k == 2 or k == 3 or k == 5 or k == 10 or k == 20 or k == 50 or k == 100 or k == 200 or k == 400 or k == 800 then
      row.ps[#row.ps + 1] = string.format("%d:%.5f", k, stat(p, "PAIN")); row.lv[#row.lv + 1] = k .. ":" .. moodle(p, "PAIN")
    end
  end
  row.ps = table.concat(row.ps, " "); row.lv = table.concat(row.lv, " ")
  ctx.emit(row)
end
for _, v in ipairs({20, 60, 120}) do
  paincase("hand " .. v, function(bd) bd:getBodyPart(BodyPartType.Hand_L):setAdditionalPain(v) end, 4.5, 800)
end
paincase("hand 60 m9", function(bd) bd:getBodyPart(BodyPartType.Hand_L):setAdditionalPain(60) end, 9, 400)
paincase("hand 60 m1", function(bd) bd:getBodyPart(BodyPartType.Hand_L):setAdditionalPain(60) end, 1, 800)
for _, v in ipairs({10, 30, 60}) do
  paincase("all " .. v, function(bd) for _, n in ipairs(PARTS) do bd:getBodyPart(BodyPartType[n]):setAdditionalPain(v) end end, 4.5, 800)
end
for _, n in ipairs({"Head", "Torso_Upper", "Foot_L", "Neck", "UpperLeg_L"}) do
  paincase("part " .. n .. " 60", function(bd) bd:getBodyPart(BodyPartType[n]):setAdditionalPain(60) end, 4.5, 400)
end
-- the statistic falls when the pain is gone
do
  setm(4.5)
  local p = newp()
  local bd = p:getBodyDamage()
  bd:getBodyPart(BodyPartType.Hand_L):setAdditionalPain(120)
  for _ = 1, 600 do breathe(); p:update() end
  local top = stat(p, "PAIN")
  bd:getBodyPart(BodyPartType.Hand_L):setAdditionalPain(0)
  local row = {kind = "pain_fall", top = top, ps = {}}
  for k = 1, 400 do breathe(); p:update(); if k == 1 or k == 10 or k == 100 or k == 400 then row.ps[#row.ps + 1] = string.format("%d:%.5f:%d", k, stat(p, "PAIN"), moodle(p, "PAIN")) end end
  row.ps = table.concat(row.ps, " ")
  ctx.emit(row)
end
ctx.emit({kind = "end"})
