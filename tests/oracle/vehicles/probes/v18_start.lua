-- V18: engine start statistics: outcome and timing by engine condition, engine quality and battery charge (spec/sim/vehicles.md E1 to E8).
-- Each round spawns one fresh car per combination, puts the key in, calls the start once, and polls the engine state for POLL updates.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local bot = ctx.player()
local POLL = 70
local ROUNDS = tonumber((ctx.read_lines("pzr_rounds.txt") or {})[1]) or 6
local combos = {}
for _, cond in ipairs({100, 70, 40, 20, 5, 0}) do
  for _, eq in ipairs({100, 50, 10}) do
    for _, bat in ipairs({1.0, 0.3, 0.05}) do combos[#combos + 1] = {cond = cond, eq = eq, bat = bat} end
  end
end
local per_batch = 18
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
