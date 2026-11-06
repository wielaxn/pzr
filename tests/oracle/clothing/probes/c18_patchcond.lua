-- c18: the condition a patch gives back: every clothing item that can have holes gets a hole at its first covered part, then a leather patch
local _ok, _err = pcall(function()
local p = newp(3)
local all = getScriptManager():getAllItems()
local PART = {"Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin", "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R", "Back"}
for i = 0, all:size() - 1 do
  local sc = all:get(i)
  if tostring(sc:getItemType()) == "base:clothing" then
    pcall(function()
      p:clearWornItems()
      local it = wear(p, sc:getFullName())
      local cov = it:getCoveredParts()
      if cov:size() == 0 then return end
      local part = BloodBodyPartType[tostring(cov:get(0))]
      local c0 = it:getCondition()
      local made = p:addHole(part)
      local c1 = it:getCondition()
      it:addPatch(p, part, instanceItem("Base.LeatherStrips"))
      ctx.emit({kind = "patchcond", full = sc:getFullName(), cm = it:getConditionMax(), n = it:getNbrOfCoveredParts(), made = tostring(made), c0 = c0, c1 = c1, c2 = it:getCondition(), holes = it:getHolesNumber(), patches = it:getPatchesNumber()})
    end)
  end
end
ctx.emit({kind = "done"})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c18", err = tostring(_err)}) end
