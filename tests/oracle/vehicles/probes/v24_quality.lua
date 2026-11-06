-- V24: start success by engine quality (condition 100, charged battery, N cars each) and the battery threshold in fine steps.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local POLL = 30
local combos = {}
for _, eq in ipairs({100, 99, 98, 96, 95, 90, 75, 60, 50, 40, 30, 25, 20, 15, 10, 5, 2}) do for i = 1, 60 do combos[#combos + 1] = {cond = 100, eq = eq, bat = 1.0} end end
for _, bat in ipairs({0.125, 0.13, 0.135, 0.14, 0.145}) do for i = 1, 6 do combos[#combos + 1] = {cond = 100, eq = 100, bat = bat} end end

local per_batch = 34
local b = 1
while b <= #combos do
  local group = {}
  for i = b, math.min(b + per_batch - 1, #combos) do
    local c = combos[i]
    local veh = VL.spawn(ctx, "Base.CarNormal", 4)
    ctx.tick(1)
    if veh then
      local tank = veh:getPartById("GasTank") tank:setContainerContentAmount(tank:getContainerCapacity())
      veh:getPartById("Engine"):setCondition(c.cond)
      veh:setEngineFeature(c.eq, veh:getEngineLoudness(), veh:getEnginePower())
      veh:getPartById("Battery"):getInventoryItem():setUsedDelta(c.bat)
      veh:setCurrentKey(veh:createVehicleKey())
      group[#group + 1] = {veh = veh, c = c, seq = {}, last = "", bat0 = veh:getBatteryCharge()}
    end
  end
  for _, g in ipairs(group) do g.veh:tryStartEngine(false) end
  for t = 1, POLL do
    ctx.tick(1)
    for _, g in ipairs(group) do
      local s = tostring(g.veh:getEngineState())
      if s ~= g.last then g.seq[#g.seq + 1] = s .. "@" .. t g.last = s end
    end
  end
  for _, g in ipairs(group) do
    ctx.emit({kind = "start", cond = g.c.cond, eq = g.c.eq, bat = g.c.bat, bat0 = g.bat0, bat1 = g.veh:getBatteryCharge(), final = g.last, seq = table.concat(g.seq, ","), eqnow = g.veh:getEngineQuality()})
    VL.remove(g.veh)
  end
  b = b + per_batch
end
