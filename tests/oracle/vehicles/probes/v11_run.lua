-- V11: running engine: fuel use, battery, lights; start without a driver; effect of engine and battery condition on the engine numbers.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local bot = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local function snap(tag, veh)
  local tank = veh:getPartById("GasTank")
  ctx.emit({tag = tag, tick = ctx.ticks(), ms = ctx.ms(), state = tostring(veh:getEngineState()), bat = veh:getBatteryCharge(), gas = veh:getRemainingFuelPercentage(),
    amt = tank:getContainerContentAmount(), hl = veh:getHeadlightsOn(), rpm = veh:getEngineSpeed(), eq = veh:getEngineQuality(), loud = veh:getEngineLoudness(), pow = veh:getEnginePower(),
    mass = veh:getMass(), maxs = veh:getMaxSpeed()})
end
local function full(veh) local t = veh:getPartById("GasTank") t:setContainerContentAmount(t:getContainerCapacity()) end
local function key(veh) local k = veh:createVehicleKey() veh:setCurrentKey(k) end
-- A: no driver
local veh = VL.spawn(ctx, "Base.CarNormal")
ctx.tick(2) full(veh) key(veh)
snap("A0", veh)
try("A tryStart no driver", function() return veh:tryStartEngine(false) end)
for i = 1, 8 do ctx.tick(3) snap("A" .. i, veh) end
-- B: driver, run, fuel use
local q = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + 3, bot:getY(), 0)
VL.remove(veh)
local v2 = VL.spawn(ctx, "Base.CarNormal")
ctx.tick(2) full(v2) key(v2)
v2:enter(0, q)
ctx.tick(2)
v2:tryStartEngine(false)
for i = 1, 12 do ctx.tick(3) snap("B" .. i, v2) end
for i = 1, 12 do ctx.tick(100) snap("Brun" .. i, v2) end
try("headlights on", function() v2:setHeadlightsOn(true) return v2:getHeadlightsOn() end)
for i = 1, 6 do ctx.tick(100) snap("Blights" .. i, v2) end
try("shutOff", function() v2:shutOff() return "ok" end)
for i = 1, 6 do ctx.tick(100) snap("Boff" .. i, v2) end
