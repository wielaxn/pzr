-- V5: engine start sequence with the key in the ignition.
local ctx = ...
local bot = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local function spawn(name)
  for k = 0, 40 do
    local sq = getCell():getGridSquare(math.floor(bot:getX()) + 4 + 3 * (k % 8), math.floor(bot:getY()) + 3 * math.floor(k / 8), 0)
    if sq then
      local veh = addVehicleDebug(name, IsoDirections.N, nil, sq)
      if veh and veh:getMass() > 0 then return veh, k end
      if veh then pcall(function() veh:permanentlyRemove() end) end
    end
  end
end
local function snap(tag, veh)
  ctx.emit({tag = tag, tick = ctx.ticks(), state = tostring(veh:getEngineState()), run = veh:isEngineRunning(), started = veh:isEngineStarted(), starting = veh:isStarting(),
    bat = veh:getBatteryCharge(), gas = veh:getRemainingFuelPercentage(), rpm = veh:getEngineSpeed(), spd = veh:getCurrentSpeedKmHour(),
    keys = veh:isKeysInIgnition(), hl = veh:getHeadlightsOn(), working = veh:isEngineWorking(), delay = veh:getStateEventDelayTimer(), loud = veh:getEngineLoudness(),
    power = veh:getEnginePower()})
end
local veh, k = spawn("Base.CarNormal")
ctx.emit({spawned = veh ~= nil, k = k})
local tank = veh:getPartById("GasTank")
tank:setContainerContentAmount(tank:getContainerCapacity())
local q = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + 3, bot:getY(), 0)
try("enter", function() return veh:enter(0, q) end)
ctx.tick(2)
snap("entered", veh)
local key
try("createVehicleKey", function() key = veh:createVehicleKey() return tostring(key) end)
try("putKey", function() veh:putKeyInIgnition(key, q) return veh:isKeysInIgnition() end)
try("setCurrentKey", function() veh:setCurrentKey(key) return tostring(veh:getCurrentKey()) end)
try("keyIsOnDoor", function() return veh:isKeyIsOnDoor() end)
snap("keys", veh)
try("tryStartEngine", function() return veh:tryStartEngine(false) end)
snap("after_call", veh)
for i = 1, 15 do ctx.tick(2) snap("w" .. i, veh) end
try("shutOff", function() return veh:shutOff() end)
for i = 1, 5 do ctx.tick(2) snap("off" .. i, veh) end
