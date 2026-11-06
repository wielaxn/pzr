-- V22: battery change over time with a driver seated: engine off with lights on / off, engine running with lights on / off.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local bot = ctx.player()
local gt = getGameTime()
local cars = {}
local function mk(tag, driver, lights, run, seat)
  local v = VL.spawn(ctx, "Base.CarNormal", 4)
  ctx.tick(1)
  v:getPartById("GasTank"):setContainerContentAmount(v:getPartById("GasTank"):getContainerCapacity())
  v:getPartById("Battery"):getInventoryItem():setUsedDelta(0.5)
  v:setCurrentKey(v:createVehicleKey())
  if driver then
    local q = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), v:getX() + 2, v:getY() + 2, 0)
    v:enter(seat or 0, q)
  end
  v:setHeadlightsOn(lights)
  if run then v:tryStartEngine(false) end
  cars[#cars + 1] = {tag = tag, v = v}
end
mk("nodriver_lights_off", false, false, false)
mk("nodriver_lights_on", false, true, false)
mk("driver_lights_off", true, false, false)
mk("driver_lights_on", true, true, false)
mk("passenger_lights_on", true, true, false, 1)
mk("driver_running_lights_off", true, false, true)
mk("driver_running_lights_on", true, true, true)
ctx.tick(40)
local function snap(label)
  for _, c in ipairs(cars) do
    ctx.emit({kind = "l", label = label, tag = c.tag, tick = ctx.ticks(), age = gt:getWorldAgeHours(), bat = c.v:getBatteryCharge(), state = tostring(c.v:getEngineState()), hl = c.v:getHeadlightsOn()})
  end
end
snap("t0")
gt:setMinutesPerDay(4)
for r = 1, 6 do ctx.tick(100) snap("f" .. r) end
gt:setMinutesPerDay(90)
