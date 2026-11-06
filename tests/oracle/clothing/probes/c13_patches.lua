-- c13: patches by fabric and tailoring level and in sequences, weight against wetness, bullets through the player hit calls, blood left by hits
local _ok, _err = pcall(function()
local p = newp(3)
local bd = p:getBodyDamage()
-- 3 patches: fabric by tailoring level
for _, lvl in ipairs({0, 3, 6, 10}) do
  pcall(function() p:setPerkLevelDebug(Perks.Tailoring, lvl) end)
  for _, fab in ipairs({"Base.RippedSheets", "Base.DenimStrips", "Base.LeatherStrips"}) do
    p:clearWornItems()
    local it = wear(p, "Base.Jacket_Padded")
    p:addHole(BloodBodyPartType.Torso_Upper)
    local f = instanceItem(fab)
    it:addPatch(p, BloodBodyPartType.Torso_Upper, f)
    local pt = it:getPatchType(BloodBodyPartType.Torso_Upper)
    ctx.emit({kind = "patchlvl", lvl = lvl, tailoring = p:getPerkLevel(Perks.Tailoring), fab = fab, bite = p:getBodyPartClothingDefense(6, true, false), scr = p:getBodyPartClothingDefense(6, false, false),
      pbite = pt:getBiteDefense(), pscr = pt:getScratchDefense(), holes = it:getHolesNumber(), cond = it:getCondition(), patches = it:getPatchesNumber()})
  end
end
-- patch twice on the same part, patch on a part without a hole, hole after patch
do
  p:clearWornItems()
  local it = wear(p, "Base.Jacket_Padded")
  local function st(tag) ctx.emit({kind = "patchseq", tag = tag, holes = it:getHolesNumber(), patches = it:getPatchesNumber(), cond = it:getCondition(), bite = p:getBodyPartClothingDefense(6, true, false), scr = p:getBodyPartClothingDefense(6, false, false)}) end
  st("fresh")
  it:addPatch(p, BloodBodyPartType.Torso_Upper, instanceItem("Base.LeatherStrips")); st("patch without hole")
  p:addHole(BloodBodyPartType.Torso_Upper); st("hole after patch")
  p:addHole(BloodBodyPartType.Torso_Lower); st("second hole")
  it:addPatch(p, BloodBodyPartType.Torso_Lower, instanceItem("Base.DenimStrips")); st("patch the second")
  it:addPatch(p, BloodBodyPartType.Torso_Lower, instanceItem("Base.RippedSheets")); st("patch the second again")
  it:removePatch(BloodBodyPartType.Torso_Lower); st("remove patch")
  it:setCondition(3); st("cond 3")
end
-- 4 weight against wetness
for _, f in ipairs({"Base.Jacket_Padded", "Base.Tshirt_Sport", "Base.Shoes_ArmyBoots", "Base.Trousers_Denim"}) do
  local it = instanceItem(f)
  local t = {}
  for _, w in ipairs({0, 1, 10, 25, 50, 75, 99, 100}) do it:setWetness(w); t[#t + 1] = w .. ":" .. string.format("%.5g", it:getWeight()) end
  ctx.emit({kind = "wetweight", full = f, base = it:getActualWeight(), wet = it:getWeightWet(), v = table.concat(t, " ")})
end
-- 5 bullets: the player hit calls with a firearm
local shooter = newp(6, 0)
local gun = instanceItem("Base.Pistol")
shooter:setPrimaryHandItem(gun)
local function bstate()
  local t = {}
  for i = 0, 16 do local b = bd:getBodyPart(BodyPartType.FromIndex(i)) if b:haveBullet() or b:HasInjury() then t[#t + 1] = i .. ":" .. (b:haveBullet() and "bullet" or "") .. string.format("%.3g", b:getHealth()) end end
  return table.concat(t, " ") .. " health " .. string.format("%.4g", bd:getHealth())
end
for _, sig in ipairs({
  {"Hit5", function() return p:Hit(gun, shooter, 5.0, false, 1.0) end},
  {"hitConsequences5", function() return p:hitConsequences(gun, shooter, false, 5.0, false) end},
  {"processHitDamage", function() return p:processHitDamage(gun, shooter, 5.0, false, 1.0) end},
  {"DamageFromWeapon", function() return bd:DamageFromWeapon(gun, 6) end},
  {"WeaponHit", function() return p:WeaponHit(shooter, gun, 5.0) end},
}) do
  bd:RestoreToFullHealth()
  local ok, r = pcall(sig[2])
  ctx.emit({kind = "bulletapi", name = sig[1], ok = ok, r = tostring(r), state = bstate()})
end
-- 6 blood and dirt left on clothing by a zombie hit (blood level of the item, of the part, dirt), by wound kind
do
  local z = IsoZombie.new(cell) z:setX(bot:getX() + 4) z:setY(bot:getY()) z:setZ(0)
  local agg = {}
  for k = 1, 600 do
    bd:RestoreToFullHealth(); p:clearWornItems()
    local it = wear(p, "Base.Tshirt_Sport")
    local ok, r = pcall(function() return bd:AddRandomDamageFromZombie(z, "", 6) end)
    local bp = bd:getBodyPart(BodyPartType.Torso_Upper)
    local kind = (bp:bitten() and "B" or "") .. (bp:scratched() and "S" or "") .. (bp:isCut() and "C" or "")
    local key = kind .. string.format("|blood%.3g|dirt%.3g|visb%.3g|total%.3g|holes%d", it:getBloodlevel(), it:getDirtiness(), it:getVisual():getBlood(BloodBodyPartType.Torso_Upper), p:getTotalBlood(), it:getHolesNumber())
    agg[key] = (agg[key] or 0) + 1
  end
  for key, n in pairs(agg) do ctx.emit({kind = "hitblood", key = key, n = n}) end
end
ctx.emit({kind = "done"})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c12", err = tostring(_err)}) end
