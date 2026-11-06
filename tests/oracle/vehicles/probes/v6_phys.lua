-- V6: does the server move a vehicle? set a speed, read speed and position over updates; engine running with the key.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local bot = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local function snap(tag, veh)
  local lv = veh:getLinearVelocity(Vector3f.new())
  ctx.emit({tag = tag, tick = ctx.ticks(), spd = veh:getCurrentSpeedKmHour(), abs = veh:getCurrentAbsoluteSpeedKmHour(), x = veh:getX(), y = veh:getY(), lvx = lv:x(), lvz = lv:z(),
    phys = veh:isPhysicsActive(), atrest = veh:isAtRest(), local_ = veh:isLocalPhysicSim(), ms = ctx.ms(), brake = veh:isBraking(), sim = veh:getCurrentSimulationLevel(),
    auth = veh:getAuthorizationDescription()})
end
local veh = VL.spawn(ctx, "Base.CarNormal")
ctx.tick(2)
snap("t0", veh)
try("setSpeedKmHour", function() veh:setSpeedKmHour(30) return veh:getCurrentSpeedKmHour() end)
snap("set", veh)
for i = 1, 10 do ctx.tick(3) snap("m" .. i, veh) end
try("setPhysicsActive", function() veh:setPhysicsActive(true) return veh:isPhysicsActive() end)
try("addImpulse", function() veh:addImpulse(Vector3f.new(0, 0, 5000), Vector3f.new(0, 0, 0)) return "ok" end)
for i = 1, 6 do ctx.tick(3) snap("i" .. i, veh) end
