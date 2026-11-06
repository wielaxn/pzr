-- V9: what the hit calls on a vehicle return and change (part conditions, driver, zombie).
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local veh = VL.spawn(ctx, "Base.CarNormal")
ctx.tick(2)
local function conds(tag)
  local t = {}
  for i = 0, veh:getPartCount() - 1 do local p = veh:getPartByIndex(i) t[p:getId()] = p:getCondition() end
  t.tag = tag t.mass = veh:getMass() t.front = veh:getBloodIntensity("Front") t.speed = veh:getCurrentSpeedKmHour()
  ctx.emit(t)
end
local function newz() local z = IsoZombie.new(getCell()) z:setX(veh:getX() + 2) z:setY(veh:getY()) z:setZ(0) return z end
conds("base")
local z = newz()
try("calculateDamageWithCharacter", function() return veh:calculateDamageWithCharacter(z) end)
try("hitCharacter", function() return veh:hitCharacter(z, 5) end)
conds("after hitCharacter")
try("damageFromHitChr", function() return veh:damageFromHitChr(z, 20) end)
conds("after damageFromHitChr")
try("addRandomDamageFromCrash", function() return veh:addRandomDamageFromCrash(z, 20) end)
conds("after addRandomDamageFromCrash")
try("addDamageFrontHitAChr", function() return veh:addDamageFrontHitAChr(30) end)
conds("after front")
try("addDamageRearHitAChr", function() return veh:addDamageRearHitAChr(30) end)
conds("after rear")
try("processHit", function() return veh:processHit(z, 20, 1) end)
conds("after processHit")
try("crash", function() return veh:crash(30, true) end)
conds("after crash")
try("Damage", function() return veh:Damage(30) end)
conds("after Damage")
try("damageObjects", function() return veh:damageObjects(30) end)
try("damagePlayers", function() return veh:damagePlayers(30) end)
try("testCollisionWithCharacter", function() return veh:testCollisionWithCharacter(z, 0.3, Vector2.new(0,0)) end)
try("getImpactVelocity", function() return veh:getImpactVelocity() end)
try("zombie after", function() return z:getHealth() end)
