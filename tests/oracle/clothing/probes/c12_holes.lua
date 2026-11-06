-- c12: what a hit does to the worn clothing: the condition lost per hole of every clothing item, and hole calls on fresh items (chance of a hole, condition lost)
local _ok, _err = pcall(function()
local p = newp(3)
local bd = p:getBodyDamage()
local _unused_parts = {"Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin", "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R", "Back"}
-- 1 the condition lost per hole, for every clothing item
local all = getScriptManager():getAllItems()
for i = 0, all:size() - 1 do
  local sc = all:get(i)
  if tostring(sc:getItemType()) == "base:clothing" then
    pcall(function()
      p:clearWornItems()
      local it = wear(p, sc:getFullName())
      ctx.emit({kind = "perhole", full = sc:getFullName(), cm = it:getConditionMax(), lc = it:getConditionLowerChance(), n = it:getNbrOfCoveredParts(), loss = it:getCondLossPerHole(), holes = tostring(it:getCanHaveHoles())})
    end)
  end
end
-- 2 the hole call on fresh items: both values of its second argument
local cells = {
  {"Base.Jacket_Padded", "Torso_Upper"}, {"Base.Jacket_Leather", "Torso_Upper"}, {"Base.Shirt_Denim", "Torso_Upper"}, {"Base.Tshirt_Sport", "Torso_Upper"}, {"Base.IceHockeyNeckGuard", "Neck"},
  {"Base.Shoes_HideBoots", "Foot_L"}, {"Base.Gloves_LeatherGlovesBrown", "Hand_L"}, {"Base.Cuirass_Metal", "Torso_Upper"}, {"Base.Hat_GasMask", "Head"}, {"Base.Hat_HockeyHelmet", "Head"},
  {"Base.Trousers_Denim", "UpperLeg_L"}, {"Base.Vest_Hunting_Grey", "Torso_Upper"}, {"Base.Shoes_Black", "Foot_L"}, {"Base.Hat_BalaclavaFull", "Head"}, {"Base.Gorget_Rag", "Neck"},
}
for _, c in ipairs(cells) do
  for _, flag in ipairs({false, true}) do
    local res = {n = 2000, ret = 0, hole = 0, cond = {}}
    for k = 1, res.n do
      p:clearWornItems()
      local it = wear(p, c[1])
      local c0, h0 = it:getCondition(), it:getHolesNumber()
      local r = p:addHoleFromZombieAttacks(BloodBodyPartType[c[2]], flag)
      if r then res.ret = res.ret + 1 end
      if it:getHolesNumber() > h0 then res.hole = res.hole + 1 end
      local d = it:getCondition() - c0
      res.cond[d] = (res.cond[d] or 0) + 1
    end
    local cs = {}
    for d, n in pairs(res.cond) do cs[#cs + 1] = d .. ":" .. n end
    ctx.emit({kind = "holecall", full = c[1], part = c[2], flag = tostring(flag), n = res.n, ret = res.ret, hole = res.hole, cond = table.concat(cs, " ")})
  end
end
ctx.emit({kind = "done"})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c12", err = tostring(_err)}) end
