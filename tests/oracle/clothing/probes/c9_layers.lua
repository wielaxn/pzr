-- c9: layers (two worn items covering the same part) and a first look at bullets
local _ok, _err = pcall(function()
local p = newp(3)
local bd = p:getBodyDamage()
local function arr(bite, bullet)
  local t = {}
  for i = 0, 17 do t[#t + 1] = string.format("%.6g", p:getBodyPartClothingDefense(i, bite, bullet)) end
  return table.concat(t, ",")
end
local list = {"Base.Tshirt_Sport", "Base.Shirt_Denim", "Base.Jacket_Padded", "Base.Jacket_Leather", "Base.Vest_Hunting_Grey", "Base.Cuirass_Metal", "Base.Hat_HockeyHelmet", "Base.Hat_GasMask",
  "Base.Hat_BalaclavaFull", "Base.IceHockeyNeckGuard", "Base.Gorget_Rag", "Base.ThighProtective_R", "Base.Trousers_Denim", "Base.Shoes_HideBoots", "Base.Gloves_LeatherGlovesBrown",
  "Base.Gloves_IceHockeyGloves_White", "Base.Apron_Garbage", "Base.Hat_WinterHat", "Base.JacketLong_Black", "Base.Shoulderpad_Wood_R", "Base.Vambrace_FullMetal_Right",
  "Base.Codpiece_Metal", "Base.HazmatSuit", "Base.Hat_FootballHelmet", "Base.Jacket_ArmyCamoDesertNew", "Base.ThighBodyArmour_L_SWAT", "Base.Shinpad_R_Rigid", "Base.Shorts_ShortSport"}
local solo = {}
for _, f in ipairs(list) do
  p:clearWornItems()
  local it = wear(p, f)
  solo[f] = {bite = arr(true, false), scr = arr(false, false), bul = arr(false, true), loc = tostring(it:getBodyLocation())}
  ctx.emit({kind = "solo", full = f, loc = solo[f].loc, bite = solo[f].bite, scr = solo[f].scr, bul = solo[f].bul})
end
for i = 1, #list do
  for j = i + 1, #list do
    p:clearWornItems()
    local a = wear(p, list[i]); local b = wear(p, list[j])
    ctx.emit({kind = "pair", a = list[i], b = list[j], worn = p:getWornItems():size(), bite = arr(true, false), scr = arr(false, false), bul = arr(false, true)})
  end
end
-- bullets
local function findfn(obj, names)
  for _, n in ipairs(names) do local ok = pcall(function() return obj[n] end) if ok and obj[n] then return n end end
end
for _, cfg in ipairs({{{}, 6}, {{"Base.Cuirass_Metal"}, 6}, {{"Base.ThighBodyArmour_L_SWAT"}, 11}, {{"Base.Codpiece_Metal"}, 10}}) do
  p:clearWornItems()
  for _, f in ipairs(cfg[1]) do wear(p, f) end
  local part = cfg[2]
  local bp = bd:getBodyPart(BodyPartType.FromIndex(part))
  local res = {n = 0, bullet = 0, hl = 0, hurt = 0}
  for k = 1, 600 do
    bd:RestoreToFullHealth()
    local ok, err = pcall(function() bp:damageFromFirearm(5.0) end)
    if not ok and k == 1 then ctx.emit({kind = "bulleterr", err = tostring(err)}) end
    res.n = res.n + 1
    if bp:haveBullet() then res.bullet = res.bullet + 1 end
    res.hl = res.hl + (100 - bp:getHealth())
    if bp:HasInjury() then res.hurt = res.hurt + 1 end
  end
  ctx.emit({kind = "bullet", worn = table.concat(cfg[1], ","), part = part, n = res.n, bullets = res.bullet, hurt = res.hurt, healthlost = res.hl, def = arr(false, true)})
end
ctx.emit({kind = "done"})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c9", err = tostring(_err)}) end
