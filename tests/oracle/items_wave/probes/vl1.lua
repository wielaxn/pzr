-- vl1: vehicle loot: the distribution tables of a few vehicle types and the contents of many spawned vehicles, per part.
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local function deep(t, depth)
  if type(t) ~= "table" then return t end
  if depth <= 0 then return "..." end
  local out = {}
  for k, v in pairs(t) do out[tostring(k)] = deep(v, depth - 1) end
  return out
end
for _, key in ipairs({"CarNormal", "SmallCar", "PickUpTruck", "Van"}) do
  ctx.emit({kind="vdist", key=key, tree=deep(VehicleDistributions[1][key], 4)})
end
local types = {"Base.CarNormal", "Base.SmallCar", "Base.PickUpTruck", "Base.Van"}
local N = 120
for _, name in ipairs(types) do
  local tally = {}
  local counts = {}
  for k = 1, N do
    local veh = VL.spawn(ctx, name)
    if veh then
      for i = 0, veh:getPartCount() - 1 do
        local part = veh:getPartByIndex(i)
        local c = part:getItemContainer()
        if c then
          local id = part:getId()
          tally[id] = tally[id] or {}
          counts[id] = counts[id] or {}
          counts[id][#counts[id] + 1] = c:getItems():size()
          for j = 0, c:getItems():size() - 1 do local ft = c:getItems():get(j):getFullType(); tally[id][ft] = (tally[id][ft] or 0) + 1 end
        end
      end
      pcall(function() VL.remove(veh) end)
    end
    if k % 5 == 0 then ctx.tick(1) end
  end
  ctx.emit({kind="vsample", name=name, n=N, tally=tally, counts=counts})
end
ctx.emit({kind="vl1_done"})
