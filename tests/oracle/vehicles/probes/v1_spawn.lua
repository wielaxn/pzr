-- V1: how a script spawns a vehicle, what its first values are.
local ctx = ...
local bot = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local sq = getCell():getGridSquare(math.floor(bot:getX()) + 4, math.floor(bot:getY()), 0)
try("square", function() return tostring(sq) end)
local veh
try("addVehicleDebug", function() veh = addVehicleDebug("Base.CarNormal", IsoDirections.N, nil, sq) return tostring(veh) end)
if veh then
  try("id", function() return veh:getId() end)
  try("script", function() return veh:getScriptName() end)
  try("mass", function() return veh:getMass() end)
  try("partcount", function() return veh:getPartCount() end)
  try("engine q", function() return veh:getEngineQuality() end)
  try("engine loud", function() return veh:getEngineLoudness() end)
  try("engine power", function() return veh:getEnginePower() end)
  try("battery", function() return veh:getBatteryCharge() end)
  try("gas", function() return veh:getRemainingFuelPercentage() end)
  try("speed", function() return veh:getCurrentSpeedKmHour() end)
  try("maxspeed", function() return veh:getMaxSpeed() end)
  try("enginestate", function() return tostring(veh:getEngineState()) end)
  try("running", function() return veh:isEngineRunning() end)
  try("keyid", function() return veh:getKeyId() end)
  try("hotwired", function() return veh:isHotwired() end)
  try("trunklocked", function() return veh:isTrunkLocked() end)
  try("alldoorslocked", function() return veh:areAllDoorsLocked() end)
  try("x", function() return veh:getX() end)
  try("rust", function() return veh:getRust() end)
  try("blood", function() return veh:getBloodIntensity("Front") end)
  try("goodcar", function() return veh:isGoodCar() end)
  for i = 0, veh:getPartCount() - 1 do
    local p = veh:getPartByIndex(i)
    local item = p:getInventoryItem()
    ctx.emit({part = p:getId(), cond = p:getCondition(), item = item and item:getFullType() or "", icond = item and item:getCondition() or -1,
      cont = p:getItemContainer() and p:getItemContainer():getCapacity() or -1, cat = p:getCategory(), installed = item ~= nil})
  end
end
try("getAllVehicles", function() return getCell():getVehicles():size() end)
