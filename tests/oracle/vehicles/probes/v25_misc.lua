-- V25: uninstalled door answers, empty tank start cost, start with the wrong key, engine door open, spawn field details, key ring, glove box and seat containers.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local bot = ctx.player()
local function ask(f) local ok, v = pcall(f) if ok then return v and true or false end return "err" end
local veh = VL.spawn(ctx, "Base.CarNormal")
local other = VL.spawn(ctx, "Base.CarNormal", 10)
ctx.tick(2)
local q = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), veh:getX() + 2, veh:getY() + 2, 0)
-- uninstalled doors
for _, id in ipairs({"DoorFrontLeft", "TrunkDoor", "EngineDoor"}) do
  local part = veh:getPartById(id)
  local item = part:getInventoryItem()
  for _, lock in ipairs({false, true}) do
    q:getInventory():clear() q:getInventory():AddItem(veh:createVehicleKey())
    part:setInventoryItem(item) part:getDoor():setLocked(lock)
    local a = {kind = "door_inst", id = id, locked = lock, installed = true}
    a.canOpen = ask(function() return veh:canOpenDoor(part, q) end) a.canLock = ask(function() return veh:canLockDoor(part, q) end) a.canUnlock = ask(function() return veh:canUnlockDoor(part, q) end)
    ctx.emit(a)
    part:setInventoryItem(nil)
    local b = {kind = "door_inst", id = id, locked = lock, installed = false}
    b.canOpen = ask(function() return veh:canOpenDoor(part, q) end) b.canLock = ask(function() return veh:canLockDoor(part, q) end) b.canUnlock = ask(function() return veh:canUnlockDoor(part, q) end)
    ctx.emit(b)
    part:setInventoryItem(item)
  end
end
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
startcase("good", function(v) v:setCurrentKey(v:createVehicleKey()) end)
startcase("no_key", function(v) end)
startcase("wrong_key", function(v) v:setCurrentKey(other:createVehicleKey()) end)
startcase("empty_tank", function(v) v:setCurrentKey(v:createVehicleKey()) v:getPartById("GasTank"):setContainerContentAmount(0) end)
startcase("no_battery", function(v) v:setCurrentKey(v:createVehicleKey()) v:getPartById("Battery"):setInventoryItem(nil) end)
startcase("tank_removed", function(v) v:setCurrentKey(v:createVehicleKey()) v:getPartById("GasTank"):setInventoryItem(nil) end)
startcase("hotwired_no_key", function(v) v:setHotwired(true) end)
startcase("engine_door_open", function(v) v:setCurrentKey(v:createVehicleKey()) v:getPartById("EngineDoor"):getDoor():setOpen(true) end)
startcase("all_doors_locked", function(v) v:setCurrentKey(v:createVehicleKey()) for _, id in ipairs({"DoorFrontLeft", "DoorFrontRight"}) do v:getPartById(id):getDoor():setLocked(true) end end)
startcase("tiny_gas", function(v) v:setCurrentKey(v:createVehicleKey()) v:getPartById("GasTank"):setContainerContentAmount(0.5) end)
startcase("tire_flat", function(v) v:setCurrentKey(v:createVehicleKey()) v:getPartById("TireFrontLeft"):setCondition(0) end)
startcase("headlights_on", function(v) v:setCurrentKey(v:createVehicleKey()) v:setHeadlightsOn(true) end)
startcase("muffler_gone", function(v) v:setCurrentKey(v:createVehicleKey()) v:getPartById("Muffler"):setInventoryItem(nil) end)
-- containers
for _, id in ipairs({"GloveBox", "TruckBed", "SeatFrontLeft", "SeatRearLeft"}) do
  local p = veh:getPartById(id)
  local c = p:getItemContainer()
  if c then
    local axes = 0
    while c:hasRoomFor(q, instanceItem("Base.Axe")) and axes < 60 do c:AddItem(instanceItem("Base.Axe")) axes = axes + 1 end
    ctx.emit({kind = "cont_fill", id = id, cap = c:getCapacity(), axes = axes, weight = c:getContentsWeight(), type = c:getType()})
  end
end
