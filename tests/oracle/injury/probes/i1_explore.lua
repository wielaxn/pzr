-- i1: what exists. The stat and moodle names, fresh stats, and which medical action tables the server holds (table keys only)
local p = newp()
local names = {}
for k, v in pairs(CharacterStat) do names[#names + 1] = tostring(k) end
table.sort(names)
ctx.emit({kind = "stats", names = table.concat(names, ",")})
local mn = {}
for k, v in pairs(MoodleType) do mn[#mn + 1] = tostring(k) end
table.sort(mn)
ctx.emit({kind = "moodles", names = table.concat(mn, ",")})
for _, s in ipairs(names) do
  local ok, v = pcall(function() return p:getStats():get(CharacterStat[s]) end)
  ctx.emit({kind = "statv", name = s, v = ok and v or "err"})
end
for _, n in ipairs({"ISApplyBandage","ISStitch","ISRemoveGlass","ISRemoveBullet","ISDisinfect","ISSplint","ISCleanBandage","ISBandageAction","ISCutAction","ISAddGlass","ISFirstAid","ISMedicalCheckAction","ISTakePillAction","ISEatFoodAction","ISCleanAction","ISBurnWash","ISApplyPoultice","ISRemoveBullet2","ISCauterize","ISHealthPanel","ISBodyPartContextMenu","ISWashYourself","ISApplyBandage2","ISUseBandage","ISDrinkFluidAction"}) do
  local t = _G[n]
  if type(t) == "table" then
    local ks = {}
    for k, v in pairs(t) do ks[#ks + 1] = tostring(k) .. ":" .. type(v) end
    table.sort(ks)
    ctx.emit({kind = "action", name = n, keys = table.concat(ks, ",")})
  else
    ctx.emit({kind = "action", name = n, t = type(t)})
  end
end
-- all globals whose name suggests medicine
local gl = {}
for k, v in pairs(_G) do
  local s = tostring(k)
  if string.find(s, "Bandage") or string.find(s, "Stitch") or string.find(s, "Splint") or string.find(s, "Medic") or string.find(s, "FirstAid") or string.find(s, "Glass") or string.find(s, "Bullet") or string.find(s, "Disinfect") or string.find(s, "Wound") or string.find(s, "Health") or string.find(s, "Infect") then gl[#gl + 1] = s .. ":" .. type(v) end
end
table.sort(gl)
ctx.emit({kind = "globals", names = table.concat(gl, ",")})
ctx.emit({kind = "end"})
