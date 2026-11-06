-- V23: does the zombie damage of a vehicle hit depend on the vehicle (mass 200 trailer, 650 small car, 1160 step van), the hit directions, or negative/odd speeds?
-- Also: script name of spawns whose mass differed from the script list in the survey (PickUpVanBuilder and VanBuilder pairs), and gas / lock / key spawn flags.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
for _, name in ipairs({"Base.Trailer", "Base.SmallCar", "Base.StepVan_Zippee", "Base.PickUpVanBuilder", "Base.VanBuilder", "Base.PickUpVanMetalworker", "Base.VanMetalworker", "Base.StepVan_Mechanic", "Base.CarLightsPolice"}) do
  local v = VL.spawn(ctx, name)
  if v then
    local sc = v:getScript()
    ctx.emit({kind = "who", asked = name, script = v:getScriptName(), full = sc and sc:getFullName() or "", scriptmass = sc and sc:getMass() or -1, init = v:getInitialMass(), mass = v:getMass(), pow = v:getEnginePower()})
    for _, sp in ipairs({3, 6, 10, 20}) do
      for rep = 1, 4 do
        local z = IsoZombie.new(getCell()) z:setX(v:getX() + 2) z:setY(v:getY()) z:setZ(0)
        local ok, r = pcall(function() return z:onHitByVehicle(v, sp, Vector2.new(0, 1), Vector2.new(0, 1)) end)
        ctx.emit({kind = "zhit_mass", script = name, mass = v:getMass(), speed = sp, ret = ok and r or nil})
      end
    end
    VL.remove(v)
  end
end
local v = VL.spawn(ctx, "Base.CarNormal")
for _, spec in ipairs({{5, 0, 1}, {5, 1, 0}, {5, -1, 0}, {5, 0, -1}, {5, 0.7, 0.7}, {-5, 0, 1}, {5.5, 0, 1}, {2.5, 0, 1}, {2.01, 0, 1}, {1000, 0, 1}}) do
  local z = IsoZombie.new(getCell()) z:setX(v:getX() + 2) z:setY(v:getY()) z:setZ(0)
  local h0 = z:getHealth()
  local ok, r = pcall(function() return z:onHitByVehicle(v, spec[1], Vector2.new(spec[2], spec[3]), Vector2.new(spec[2], spec[3])) end)
  ctx.emit({kind = "zhit_odd", speed = spec[1], dx = spec[2], dy = spec[3], ret = ok and r or tostring(r), h0 = h0, h1 = z:getHealth(), dead = z:isDead()})
end
-- zombie health distribution of script-made zombies
local hs = {}
for i = 1, 400 do local z = IsoZombie.new(getCell()) hs[#hs + 1] = z:getHealth() end
table.sort(hs)
ctx.emit({kind = "zhealth", n = #hs, min = hs[1], q1 = hs[100], med = hs[200], q3 = hs[300], max = hs[#hs]})
