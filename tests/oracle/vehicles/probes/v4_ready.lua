-- V4: how many server updates a spawned vehicle needs before its engine numbers are set; repeated 6 times at the same place.
local ctx = ...
local bot = ctx.player()
for rep = 1, 6 do
  local sq = getCell():getGridSquare(math.floor(bot:getX()) + 4 + rep * 3, math.floor(bot:getY()), 0)
  local veh = addVehicleDebug("Base.CarNormal", IsoDirections.N, nil, sq)
  local waited = 0
  local first = {mass = veh:getMass(), eq = veh:getEngineQuality(), cap = veh:getPartById("GasTank"):getContainerCapacity(), sq = tostring(veh:getSquare())}
  while veh:getMass() <= 0 and waited < 200 do ctx.tick(1) waited = waited + 1 end
  ctx.emit({rep = rep, waited = waited, first = first, mass = veh:getMass(), eq = veh:getEngineQuality(), sqnow = tostring(veh:getSquare()),
    cap = veh:getPartById("GasTank"):getContainerCapacity(), id = veh:getId(), x = veh:getX(), y = veh:getY(), botx = bot:getX(), boty = bot:getY()})
end
