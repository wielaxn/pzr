-- V19: what a parked or idling vehicle does as time passes: battery drain with lights, charge while running, stall with an empty tank, fuel, part conditions.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local gt = getGameTime()
local function mk(tag, setup)
  local v = VL.spawn(ctx, "Base.CarNormal", 4)
  ctx.tick(1)
  local tank = v:getPartById("GasTank")
  tank:setContainerContentAmount(tank:getContainerCapacity())
  v:getPartById("Battery"):getInventoryItem():setUsedDelta(0.5)
  v:setCurrentKey(v:createVehicleKey())
  setup(v)
  return {tag = tag, v = v}
end
local cars = {
  mk("parked", function(v) end),
  mk("lights_off_engine_off", function(v) v:setHeadlightsOn(false) end),
  mk("lights_on_engine_off", function(v) v:setHeadlightsOn(true) end),
  mk("running", function(v) v:tryStartEngine(false) end),
  mk("running_lights", function(v) v:tryStartEngine(false) v:setHeadlightsOn(true) end),
  mk("running_empty_tank", function(v) v:getPartById("GasTank"):setContainerContentAmount(0) v:tryStartEngine(false) end),
  mk("running_engine5", function(v) v:getPartById("Engine"):setCondition(5) v:tryStartEngine(false) end),
  mk("running_bat0", function(v) v:getPartById("Battery"):getInventoryItem():setUsedDelta(0.0) v:tryStartEngine(false) end),
  mk("lights_on_bat_low", function(v) v:getPartById("Battery"):getInventoryItem():setUsedDelta(0.02) v:setHeadlightsOn(true) end),
}
ctx.tick(60)
local function snap(label)
  for _, c in ipairs(cars) do
    local v = c.v
    local t = {kind = "w", label = label, tag = c.tag, tick = ctx.ticks(), age = gt:getWorldAgeHours(), tod = gt:getTimeOfDay(), bat = v:getBatteryCharge(), gas = v:getRemainingFuelPercentage(),
      state = tostring(v:getEngineState()), hl = v:getHeadlightsOn(), mass = v:getMass(), x = v:getX(), y = v:getY(), sim = v:getCurrentSimulationLevel(), eq = v:getEngineQuality()}
    local conds, n = 0, 0
    for i = 0, v:getPartCount() - 1 do conds = conds + v:getPartByIndex(i):getCondition() n = n + 1 end
    t.condsum = conds
    ctx.emit(t)
  end
end
snap("t0")
local normal = gt:getMinutesPerDay()
ctx.emit({kind = "mpd", normal = normal, factor = gt:getDeltaMinutesPerDay()})
for round = 1, 8 do ctx.tick(100) snap("n" .. round) end
gt:setMinutesPerDay(4)
ctx.emit({kind = "mpd", now = gt:getMinutesPerDay(), factor = gt:getDeltaMinutesPerDay()})
for round = 1, 8 do ctx.tick(100) snap("f" .. round) end
gt:setMinutesPerDay(normal)
