-- i18: the Pain moodle against the Pain statistic: set the statistic, update, read the moodle each update; and what the moodle follows when the statistic falls
setm(4.5)
for _, v in ipairs({5, 9, 11, 14, 19, 21, 45, 55, 70, 80, 99}) do
  local p = newp()
  p:getStats():set(CharacterStat.PAIN, v)
  local row = {kind = "painlag", v = v, lv = {}, ps = {}}
  for k = 1, 130 do
    breathe(); p:update()
    if k <= 4 or k == 10 or k == 20 or k == 40 or k == 60 or k == 80 or k == 100 or k == 120 or k == 130 then
      row.lv[#row.lv + 1] = k .. ":" .. moodle(p, "PAIN"); row.ps[#row.ps + 1] = string.format("%d:%.3f", k, stat(p, "PAIN"))
    end
  end
  row.lv = table.concat(row.lv, " "); row.ps = table.concat(row.ps, " ")
  ctx.emit(row)
end
-- single-part pain weights: the first-update change of the statistic for 100 added pain on each part
for _, n in ipairs(PARTS) do
  local p = newp()
  p:getBodyDamage():getBodyPart(BodyPartType[n]):setAdditionalPain(100)
  p:update()
  ctx.emit({kind = "painw", part = n, ps = stat(p, "PAIN")})
end
ctx.emit({kind = "end"})
