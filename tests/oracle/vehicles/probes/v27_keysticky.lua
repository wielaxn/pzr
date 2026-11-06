-- V27: does a no-key start succeed after an earlier keyed start at the same place (v25 saw one such success)?
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local bot = ctx.player()
local function ask(f) local ok, v = pcall(f) if ok then return v and true or false end return "err" end
local veh = VL.spawn(ctx, "Base.CarNormal")
local other = VL.spawn(ctx, "Base.CarNormal", 10)
ctx.tick(2)
local q = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), veh:getX() + 2, veh:getY() + 2, 0)
-- start cases: wrong key, no key, empty tank, battery removed, engine door open, locked doors
local function startcase(tag, setup)
  local v = VL.spawn(ctx, "Base.CarNormal", 4)
  ctx.tick(1)
  local tank = v:getPartById("GasTank") tank:setContainerContentAmount(tank:getContainerCapacity())
  v:getPartById("Engine"):setCondition(100) v:setEngineFeature(100, v:getEngineLoudness(), v:getEnginePower())
  v:getPartById("Battery"):getInventoryItem():setUsedDelta(1.0)
  setup(v)
  local b0 = v:getBatteryCharge()
  v:tryStartEngine(false)
  local seq, last = {}, ""
  for t = 1, 30 do ctx.tick(1) local s = tostring(v:getEngineState()) if s ~= last then seq[#seq + 1] = s .. "@" .. t last = s end end
  ctx.emit({kind = "startcase", tag = tag, seq = table.concat(seq, ","), dbat = v:getBatteryCharge() - b0, gas = v:getRemainingFuelPercentage()})
  VL.remove(v)
end
startcase("no_key_first", function(v) end)
startcase("good", function(v) v:setCurrentKey(v:createVehicleKey()) end)
startcase("no_key_after_good", function(v) end)
startcase("no_key_again", function(v) end)
startcase("wrong_key", function(v) v:setCurrentKey(other:createVehicleKey()) end)
startcase("no_key_after_wrong", function(v) end)
ctx.tick(30)
startcase("no_key_after_wait", function(v) end)
