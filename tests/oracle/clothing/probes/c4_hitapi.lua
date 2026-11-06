-- c4: how a script can make a zombie hit a player: which calls exist and what each changes
local p = newp(3)
local jk = wear(p, "Base.Jacket_Padded")
local bd = p:getBodyDamage()
local z
try("zombie", function() z = IsoZombie.new(cell) z:setX(bot:getX() + 4) z:setY(bot:getY()) z:setZ(0) return z:getX() end)
local function state()
  local t = {}
  for i = 0, 16 do
    local bp = bd:getBodyPart(BodyPartType.FromIndex(i))
    t[#t + 1] = i .. ":" .. (bp:bitten() and "B" or "") .. (bp:scratched() and "S" or "") .. (bp:isCut() and "C" or "") .. (bp:isDeepWounded() and "D" or "") .. (bp:HasInjury() and "i" or "")
  end
  return table.concat(t, " ") .. " | cond " .. jk:getCondition() .. " holes " .. jk:getHolesNumber() .. " health " .. bd:getHealth()
end
try("state0", state)
try("bodypart FromIndex", function() return tostring(BodyPartType.FromIndex(6)) end)
try("ARDFZ 1arg", function() return tostring(bd:AddRandomDamageFromZombie(z)) end)
try("state1", state)
try("ARDFZ 2arg", function() return tostring(bd:AddRandomDamageFromZombie(z, "")) end)
try("state2", state)
try("RestoreToFullHealth", function() bd:RestoreToFullHealth() return state() end)
try("addHoleFromZombieAttacks", function() return tostring(p:addHoleFromZombieAttacks(BloodBodyPartType.Torso_Upper, false)) end)
try("state3", state)
try("addHoleFromZombieAttacks true", function() return tostring(p:addHoleFromZombieAttacks(BloodBodyPartType.Torso_Upper, true)) end)
try("state4", state)
try("testDefense", function() return tostring(p:testDefense(z)) end)
try("Hit", function() return tostring(p:Hit(z)) end)
try("hitConsequences", function() return tostring(p:hitConsequences(nil, z, false, 1.0, false)) end)
try("state5", state)
try("DamageFromWeapon", function() return tostring(bd:DamageFromWeapon(nil)) end)
try("getHitInfoList", function() return tostring(p:getHitInfoList()) end)
try("AddDamage", function() return tostring(bd:AddDamage(BodyPartType.Torso_Upper, 10)) end)
try("state6", state)
