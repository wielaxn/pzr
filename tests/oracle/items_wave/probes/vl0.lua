-- vl0: exploration of vehicle loot: the distribution table, a spawned vehicle's containers, what fills them.
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local function val(f) local ok, v = pcall(f); if ok then return v end return "ERR:" .. tostring(v) end
ctx.emit({kind="vd", vd=type(VehicleDistributions), n1=type(VehicleDistributions and VehicleDistributions[1])})
local keys = {}
if VehicleDistributions and VehicleDistributions[1] then for k in pairs(VehicleDistributions[1]) do keys[#keys + 1] = k end end
table.sort(keys)
ctx.emit({kind="vdkeys", keys=keys})
local carKeys = {}
for _, k in ipairs(keys) do
  local d = VehicleDistributions[1][k]
  if type(d) == "table" then
    local sub = {}
    for sk, sv in pairs(d) do sub[#sub + 1] = sk .. ":" .. type(sv) end
    table.sort(sub)
    carKeys[#carKeys + 1] = k .. "{" .. table.concat(sub, ",") .. "}"
  end
end
ctx.emit({kind="vdshape", v=carKeys})
for _, name in ipairs({"Base.CarNormal", "Base.PickUpTruck", "Base.SmallCar", "Base.Van"}) do
  local veh = VL.spawn(ctx, name)
  if veh then
    local parts = {}
    for i = 0, veh:getPartCount() - 1 do
      local part = veh:getPartByIndex(i)
      local c = part:getItemContainer()
      if c then parts[#parts + 1] = part:getId() .. ":" .. c:getItems():size() .. "/" .. c:getCapacity() end
    end
    ctx.emit({kind="veh", name=name, script=val(function() return veh:getScriptName() end), parts=parts})
    pcall(function() VL.remove(veh) end)
  else ctx.emit({kind="veh_fail", name=name}) end
end
-- the fill functions of the item picker
for _, name in ipairs({"fillContainerType", "fillContainer", "getItemContainer", "rollContainerItem", "getLootDebugString"}) do ctx.emit({kind="fn", name=name, t=type(ItemPicker[name])}) end
ctx.emit({kind="vl0_done"})
