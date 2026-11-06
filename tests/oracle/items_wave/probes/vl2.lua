-- vl2: vehicle loot, full tables of four vehicle types and per-vehicle contents of 300 spawned vehicles each (which list set a vehicle used).
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local function deep(t, depth)
  if type(t) ~= "table" then return t end
  if depth <= 0 then return "..." end
  local out = {}
  for k, v in pairs(t) do out[tostring(k)] = deep(v, depth - 1) end
  return out
end
for _, key in ipairs({"CarNormal", "PickUpTruck"}) do
  ctx.emit({kind="vdist_full", key=key, tree=deep(VehicleDistributions[1][key], 9)})
end
local N = 300
for _, name in ipairs({"Base.CarNormal", "Base.PickUpTruck"}) do
  local per = {}
  for k = 1, N do
    local veh = VL.spawn(ctx, name)
    if veh then
      local row = {}
      for i = 0, veh:getPartCount() - 1 do
        local part = veh:getPartByIndex(i)
        local c = part:getItemContainer()
        if c then
          local list = {}
          for j = 0, c:getItems():size() - 1 do list[#list + 1] = c:getItems():get(j):getFullType() end
          table.sort(list)
          row[part:getId()] = list
        end
      end
      per[#per + 1] = row
      pcall(function() VL.remove(veh) end)
    end
    if k % 5 == 0 then ctx.tick(1) end
  end
  ctx.emit({kind="vspawn", name=name, n=#per, per=per})
end
ctx.emit({kind="vl2_done"})
