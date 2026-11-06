-- V21: vehicle damage calls from a fresh state: every part at 100 (and tires/doors present), the call, the per-part drop. Many repeats for the random parts.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local N = 60
local xs = {1, 2, 3, 5, 8, 10, 15, 20, 30, 40, 50, 80, 100}
local calls = {
  {"front", function(v, x) v:addDamageFrontHitAChr(x) end},
  {"rear", function(v, x) v:addDamageRearHitAChr(x) end},
  {"crash_front", function(v, x) v:crash(x, true) end},
  {"crash_rear", function(v, x) v:crash(x, false) end},
  {"damage", function(v, x) v:Damage(x) end},
}
for _, name in ipairs({"Base.CarNormal", "Base.VanMail"}) do
  local v = VL.spawn(ctx, name)
  ctx.tick(1)
  local parts = {}
  for i = 0, v:getPartCount() - 1 do parts[#parts + 1] = v:getPartByIndex(i) end
  for _, c in ipairs(calls) do
    for _, x in ipairs(xs) do
      for rep = 1, N do
        for _, p in ipairs(parts) do p:setCondition(100) end
        c[2](v, x)
        local d = {}
        for _, p in ipairs(parts) do local k = p:getCondition() if k ~= 100 then d[p:getId()] = 100 - k end end
        ctx.emit({kind = "dmg", veh = name, call = c[1], x = x, rep = rep, d = d})
      end
    end
  end
  VL.remove(v)
end
