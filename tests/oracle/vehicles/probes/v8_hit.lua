-- V8: which calls on a vehicle and a zombie exist for a hit, and what they change. Calls are made with wrong argument counts on purpose to read the error text.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local bot = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local veh = VL.spawn(ctx, "Base.CarNormal")
ctx.tick(2)
local z = IsoZombie.new(getCell())
z:setX(veh:getX() + 2) z:setY(veh:getY()) z:setZ(0)
try("zombie health", function() return z:getHealth() end)
try("zombie dead", function() return z:isDead() end)
for _, name in ipairs({"hitCharacter", "calculateDamageWithCharacter", "damageFromHitChr", "addRandomDamageFromCrash", "testCollisionWithCharacter", "processHit",
    "damageObjects", "damagePlayers", "crash", "Damage", "Collision", "hitAnimal", "getImpactVelocity", "isCollidedWithVehicle", "addDamageFrontHitAChr", "addDamageRearHitAChr", "setGeneralPartCondition"}) do
  try(name .. " 0 args", function() return veh[name](veh) end)
end
try("onHitByVehicle 0", function() return z:onHitByVehicle() end)
try("onHitByVehicle", function() return z:onHitByVehicle(veh, 30, Vector2.new(0, 1), Vector2.new(0, 1)) end)
try("zombie health after", function() return z:getHealth() end)
try("zombie dead after", function() return z:isDead() end)
try("zombie state", function() return tostring(z:getCurrentState()) end)
