-- c8: condition, holes, patches, blood, dirt, weight and speed readings of worn clothing
local _ok, _err = pcall(function()
local p = newp(3)
local bd = p:getBodyDamage()
local function pack(bite, bullet)
  local t = {}
  for i = 0, 17 do
    local v = p:getBodyPartClothingDefense(i, bite, bullet)
    if v ~= 0 then t[#t + 1] = i .. ":" .. string.format("%.6g", v) end
  end
  return table.concat(t, ",")
end
local function fresh(full) p:clearWornItems() return wear(p, full) end
-- 1 defence against condition
for _, f in ipairs({"Base.Shoes_HideBoots", "Base.Jacket_Leather", "Base.Hat_HockeyHelmet", "Base.Cuirass_Metal"}) do
  local it = fresh(f)
  local cm = it:getConditionMax()
  for c = cm, 0, -1 do
    it:setCondition(c)
    ctx.emit({kind = "condsweep", full = f, cm = cm, c = c, pct = it:getCurrentCondition(), bite = pack(true, false), scr = pack(false, false), bul = pack(false, true)})
  end
end
-- 2 holes: the blood part names, adding a hole to each part of a leather jacket
local BB = {}
for _, n in ipairs({"Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin", "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R", "Back", "Elbows", "Knees"}) do
  local ok, v = pcall(function() return BloodBodyPartType[n] end)
  BB[#BB + 1] = {n, ok and v or nil}
end
ctx.emit({kind = "bbnames", v = (function() local t = {} for _, e in ipairs(BB) do t[#t + 1] = e[1] .. "=" .. tostring(e[2]) end return table.concat(t, " ") end)()})
try("bb index", function() local t = {} for _, e in ipairs(BB) do if e[2] then t[#t + 1] = e[1] .. "=" .. tostring(e[2]:index()) end end return table.concat(t, " ") end)
for _, e in ipairs(BB) do
  if e[2] then
    local it = fresh("Base.JacketLong_Black")
    local before = pack(true, false)
    local ok, r = pcall(function() return p:addHole(e[2]) end)
    local ok2, r2 = pcall(function() return it:getVisual():getHole(e[2]) end)
    ctx.emit({kind = "hole", part = e[1], ok = ok, r = tostring(r), vis = tostring(r2), holes = it:getHolesNumber(), cond = it:getCondition(), condloss = it:getCondLossPerHole(), before = before, after = pack(true, false), scr = pack(false, false)})
  end
end
-- 3 patches
for _, fab in ipairs({"Base.RippedSheets", "Base.DenimStrips", "Base.LeatherStrips", "Base.Thread", "Base.Needle"}) do
  local ok, fi = pcall(function() return instanceItem(fab) end)
  ctx.emit({kind = "fabric", item = fab, ok = ok, v = tostring(fi), cat = ok and tostring(fi:getFullType()) or ""})
end
local function patchtest(garment, fab, part)
  local it = fresh(garment)
  p:addHole(part)
  local h1, b1, s1, c1 = it:getHolesNumber(), pack(true, false), pack(false, false), it:getCondition()
  local f = instanceItem(fab)
  local ok, err = pcall(function() it:addPatch(p, part, f) end)
  local ptype = "?"
  pcall(function() ptype = tostring(it:getPatchType(part)) end)
  local pd = "?"
  pcall(function() local pt = it:getPatchType(part) pd = tostring(pt:getBiteDefense()) .. "|" .. tostring(pt:getScratchDefense()) .. "|" .. tostring(pt:getFabricTypeName()) end)
  ctx.emit({kind = "patch", garment = garment, fab = fab, ok = ok, err = tostring(err), holes0 = h1, bite0 = b1, scr0 = s1, cond0 = c1, holes1 = it:getHolesNumber(), patches = it:getPatchesNumber(), bite1 = pack(true, false), scr1 = pack(false, false), cond1 = it:getCondition(), ptype = ptype, pd = pd})
end
for _, g in ipairs({"Base.JacketLong_Black", "Base.Tshirt_Sport", "Base.Trousers_Denim"}) do
  for _, fab in ipairs({"Base.RippedSheets", "Base.DenimStrips", "Base.LeatherStrips"}) do
    patchtest(g, fab, BB[7][2])
  end
end
-- 4 blood and dirt
do
  local it = fresh("Base.Tshirt_Sport")
  local function bl() return string.format("blood %.4g|%.4g dirt %.4g|%.4g wt %.5g", it:getBloodlevel(), it:getBloodLevel(), it:getDirtiness(), it:getDirt(BloodBodyPartType.Torso_Upper), it:getActualWeight()) end
  ctx.emit({kind = "blood", step = "start", v = bl()})
  try("addBlood", function() p:addBlood(BloodBodyPartType.Torso_Upper, false, true, true) return bl() end)
  try("addDirt", function() p:addDirt(BloodBodyPartType.Torso_Upper, nil, true) return bl() end)
  try("addLotsOfDirt", function() p:addLotsOfDirt(nil, 1, true) return bl() end)
  try("total blood", function() return p:getTotalBlood() end)
  try("hasBloody/Dirty", function() return tostring(p:hasBloodyClothing()) .. tostring(p:hasDirtyClothing()) end)
  try("visual blood", function() return tostring(it:getVisual():getBlood(BloodBodyPartType.Torso_Upper)) .. "|" .. tostring(it:getVisual():getDirt(BloodBodyPartType.Torso_Upper)) end)
  try("setDirtiness", function() it:setDirtiness(50) return bl() end)
  try("visual removeDirt", function() it:getVisual():removeDirt() return bl() end)
  try("visual removeBlood", function() it:getVisual():removeBlood() return bl() end)
end
-- 5 dirt over time
do
  local it = fresh("Base.Tshirt_Sport")
  set_m(4.5)
  local t = {}
  for u = 1, 3000 do p:update() if u % 500 == 0 then t[#t + 1] = u .. ":" .. string.format("%.4g/%.4g", it:getDirtiness(), it:getBloodlevel()) end end
  ctx.emit({kind = "dirttime", v = table.concat(t, " "), inc = it:getClothingDirtynessIncreaseLevel()})
end
-- 6 weight
do
  local f = "Base.Jacket_Padded"
  local it = instanceItem(f)
  local w0, ww = it:getWeight(), it:getActualWeight()
  p:getInventory():AddItem(it)
  local carried0 = p:getInventory():getCapacityWeight()
  p:setWornItem(it:getBodyLocation(), it)
  local carried1 = p:getInventory():getCapacityWeight()
  it:setWetness(100)
  local w100 = it:getWeight()
  local ww100 = it:getActualWeight()
  local wetw = it:getWeightWet()
  local c2 = p:getInventory():getCapacityWeight()
  ctx.emit({kind = "weight", w0 = w0, actual = ww, carried_loose = carried0, carried_worn = carried1, wet100 = w100, actual_wet = ww100, weightwet = wetw, carried_wet = c2})
end
-- 7 speed
do
  local function read(tag)
    local t = {}
    for _, fn in ipairs({"getRunSpeedModifier", "getWalkSpeedModifier", "getCombatSpeedModifier", "calculateBaseSpeed", "getMoveSpeed", "getFallChance", "getClothingDiscomfortModifier", "getMaxWeight"}) do
      local ok, v = pcall(function() return p[fn](p) end)
      t[#t + 1] = fn .. "=" .. (ok and tostring(v) or "E")
    end
    set_m(4.5) p:update()
    ctx.emit({kind = "speed", tag = tag, v = table.concat(t, " "), var_run = tostring(p:getVariableFloat("WalkSpeed", -1)) })
  end
  p:clearWornItems()
  read("none")
  wear(p, "Base.Jacket_Padded"); read("padded")
  wear(p, "Base.Shoes_ArmyBoots"); read("padded+boots")
  wear(p, "Base.Trousers_Denim"); read("+jeans")
end
ctx.emit({kind = "done"})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c8_state", err = tostring(_err)}) end
