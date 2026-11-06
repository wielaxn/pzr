-- V20: engine start sweeps: success by engine quality (condition 100), by battery charge (fine steps), by engine condition (quality 100).
-- Each round spawns one fresh car per combination, puts the key in, calls the start once, and polls the engine state for POLL updates.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local bot = ctx.player()
local POLL = 100
local ROUNDS = 1
local combos = {}
for _, eq in ipairs({100, 90, 80, 70, 60, 50, 40, 30, 20, 10, 1}) do for i = 1, 30 do combos[#combos + 1] = {cond = 100, eq = eq, bat = 1.0} end end
for _, bat in ipairs({0.06, 0.08, 0.1, 0.12, 0.15, 0.2, 0.25, 0.3}) do for i = 1, 6 do combos[#combos + 1] = {cond = 100, eq = 100, bat = bat} end end
for _, cond in ipairs({80, 60, 40, 30, 20, 10, 5, 2, 1}) do for i = 1, 20 do combos[#combos + 1] = {cond = cond, eq = 100, bat = 1.0} end end
local per_batch = 30
for round = 1, ROUNDS do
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
        local ld, pw = veh:getEngineLoudness(), veh:getEnginePower()
        veh:setEngineFeature(c.eq, ld, pw)
        veh:getPartById("Battery"):getInventoryItem():setUsedDelta(c.bat)
        veh:setCurrentKey(veh:createVehicleKey())
        group[#group + 1] = {veh = veh, c = c, seq = {}, last = "", bat0 = veh:getBatteryCharge(), t = 0}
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
      ctx.emit({kind = "start", round = round, cond = g.c.cond, eq = g.c.eq, bat = g.c.bat, bat0 = g.bat0, bat1 = g.veh:getBatteryCharge(), final = g.last, seq = table.concat(g.seq, ","),
        eqnow = g.veh:getEngineQuality(), econd = g.veh:getPartById("Engine"):getCondition()})
      VL.remove(g.veh)
    end
    b = b + per_batch
  end
end
