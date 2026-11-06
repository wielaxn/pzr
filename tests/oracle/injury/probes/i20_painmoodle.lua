-- i20: the Pain moodle level and the Pain statistic every 5 updates while the added pain is on, and after it is taken away
setm(4.5)
local function course(label, v, n_on, n_off, parts)
  local p = newp()
  local bd = p:getBodyDamage()
  for _, nme in ipairs(parts) do bd:getBodyPart(BodyPartType[nme]):setAdditionalPain(v) end
  local row = {kind = "pm", label = label, v = v, on = {}, off = {}}
  for k = 1, n_on do
    breathe(); p:update()
    if k % 5 == 0 then row.on[#row.on + 1] = string.format("%d/%.2f/%d", k, stat(p, "PAIN"), moodle(p, "PAIN")) end
  end
  for _, nme in ipairs(parts) do bd:getBodyPart(BodyPartType[nme]):setAdditionalPain(0) end
  for k = 1, n_off do
    breathe(); p:update()
    if k % 5 == 0 then row.off[#row.off + 1] = string.format("%d/%.2f/%d", k, stat(p, "PAIN"), moodle(p, "PAIN")) end
  end
  row.on = table.concat(row.on, " "); row.off = table.concat(row.off, " ")
  ctx.emit(row)
end
course("all 30", 30, 260, 300, PARTS)
course("all 60", 60, 260, 300, PARTS)
course("all 100", 100, 200, 300, PARTS)
course("hand 120", 120, 400, 300, {"Hand_L"})
ctx.emit({kind = "end"})
