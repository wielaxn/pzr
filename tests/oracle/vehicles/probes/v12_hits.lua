-- Vehicle hits (spec/sim/vehicles.md H1 to H8). (a) zombie hit by vehicle: speed sweep, many zombies; (b) vehicle damage calls: sweeps with many repeats.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local function newz(veh, dx, dy) local z = IsoZombie.new(getCell()) z:setX(veh:getX() + (dx or 2)) z:setY(veh:getY() + (dy or 0)) z:setZ(0) return z end
local veh = VL.spawn(ctx, "Base.CarNormal")
ctx.tick(2)
local N = 40
local speeds = {0, 1, 2, 3, 4, 5, 6, 8, 10, 12, 15, 18, 20, 25, 30, 40, 50, 60, 80, 100}
for _, sp in ipairs(speeds) do
  for rep = 1, N do
    local z = newz(veh)
    local h0 = z:getHealth()
    local ok, r = pcall(function() return z:onHitByVehicle(veh, sp, Vector2.new(0, 1), Vector2.new(0, 1)) end)
    ctx.emit({kind = "zhit", speed = sp, rep = rep, h0 = h0, ret = ok and r or nil, err = (not ok) and tostring(r) or nil, h1 = z:getHealth(), dead = z:isDead(),
      knocked = z:isKnockedDown(), onfloor = z:isOnFloor(), fall = z:isFallOnFront(), hitreact = z:getHitReaction() or ""})
  end
end
-- other directions and a heavy vehicle
local big = VL.spawn(ctx, "Base.VanMail")
ctx.tick(1)
for _, v in ipairs({veh, big}) do
  for _, sp in ipairs({5, 10, 20, 40}) do
    for rep = 1, 10 do
      local z = newz(v)
      local ok, r = pcall(function() return z:onHitByVehicle(v, sp, Vector2.new(0, 1), Vector2.new(0, 1)) end)
      ctx.emit({kind = "zhit_veh", script = v:getScriptName(), mass = v:getMass(), speed = sp, rep = rep, h0 = 0, ret = ok and r or nil, h1 = z:getHealth(), dead = z:isDead()})
    end
  end
end
-- vehicle damage calls, part condition drop by category, N repeats on fresh copies
local function condmap(v) local t = {} for i = 0, v:getPartCount() - 1 do local p = v:getPartByIndex(i) t[p:getId()] = p:getCondition() end return t end
local calls = {
  {"front", function(v, x) v:addDamageFrontHitAChr(x) end, {5, 10, 20, 30, 50, 80}},
  {"rear", function(v, x) v:addDamageRearHitAChr(x) end, {5, 10, 20, 30, 50, 80}},
  {"crash", function(v, x) v:crash(x, true) end, {5, 10, 20, 30, 50, 80}},
  {"crash_back", function(v, x) v:crash(x, false) end, {5, 10, 20, 30, 50, 80}},
  {"Damage", function(v, x) v:Damage(x) end, {5, 10, 20, 30, 50, 80}},
}
for _, c in ipairs(calls) do
  for _, x in ipairs(c[3]) do
    for rep = 1, 25 do
      local v = VL.spawn(ctx, "Base.CarNormal")
      if v then
        local before = condmap(v)
        c[2](v, x)
        local after = condmap(v)
        local d = {}
        for k, b in pairs(before) do if after[k] ~= b then d[k] = after[k] - b end end
        ctx.emit({kind = "vdmg", call = c[1], arg = x, rep = rep, d = d, mass = v:getMass(), front = v:getBloodIntensity("Front"), rear = v:getBloodIntensity("Rear")})
        VL.remove(v)
      end
    end
    ctx.tick(1)
  end
end
