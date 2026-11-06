-- V26: does starting need a key? Driver seated or not; key in the ignition, key only in the driver's pocket, wrong key, hot-wired; both values of the start call's flag.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local bot = ctx.player()
local other = VL.spawn(ctx, "Base.CarNormal", 10)
ctx.tick(1)
local function case(tag, driver, setup, flag, reps)
  for rep = 1, reps or 1 do
    local v = VL.spawn(ctx, "Base.CarNormal", 4)
    ctx.tick(1)
    v:getPartById("GasTank"):setContainerContentAmount(v:getPartById("GasTank"):getContainerCapacity())
    v:getPartById("Engine"):setCondition(100) v:setEngineFeature(100, v:getEngineLoudness(), v:getEnginePower())
    v:getPartById("Battery"):getInventoryItem():setUsedDelta(1.0)
    local q
    if driver then q = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), v:getX() + 2, v:getY() + 2, 0) v:enter(0, q) end
    setup(v, q)
    local b0 = v:getBatteryCharge()
    v:tryStartEngine(flag)
    local seq, last = {}, ""
    for t = 1, 30 do ctx.tick(1) local s = tostring(v:getEngineState()) if s ~= last then seq[#seq + 1] = s .. "@" .. t last = s end end
    ctx.emit({kind = "keycase", tag = tag, driver = driver, flag = flag, rep = rep, seq = table.concat(seq, ","), dbat = v:getBatteryCharge() - b0, hot = v:isHotwired(), keys = v:isKeysInIgnition()})
    VL.remove(v)
  end
end
for _, driver in ipairs({false, true}) do
  for _, flag in ipairs({false, true}) do
    case("no_key", driver, function(v, q) end, flag)
    case("current_key", driver, function(v, q) v:setCurrentKey(v:createVehicleKey()) end, flag)
    case("key_in_pocket", driver, function(v, q) if q then q:getInventory():AddItem(v:createVehicleKey()) end end, flag)
    case("wrong_key_current", driver, function(v, q) v:setCurrentKey(other:createVehicleKey()) end, flag)
    case("hotwired", driver, function(v, q) v:setHotwired(true) end, flag)
    case("hotwired_broken", driver, function(v, q) v:setHotwired(true) v:setHotwiredBroken(true) end, flag)
  end
end
