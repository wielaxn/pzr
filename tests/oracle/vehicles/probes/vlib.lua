-- shared helpers of the vehicle probes (pasted at the top of each probe; kept in one file so the copies stay equal)
local VLIB = {}
function VLIB.spawn(ctx, name, dx)
  local bot = ctx.player()
  for k = 0, 40 do
    local sq = getCell():getGridSquare(math.floor(bot:getX()) + (dx or 4) + 3 * (k % 8), math.floor(bot:getY()) + 3 * math.floor(k / 8), 0)
    if sq then
      local veh = addVehicleDebug(name, IsoDirections.N, nil, sq)
      if veh and veh:getMass() > 0 then return veh, k end
      if veh then pcall(function() veh:permanentlyRemove() end) end
    end
  end
  return nil
end
function VLIB.remove(veh) pcall(function() veh:permanentlyRemove() end) end
return VLIB
