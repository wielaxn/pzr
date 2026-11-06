-- V28: which script a spawn by name really gets (some names give another vehicle), for every vehicle script of the install, including the ones without parts.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local names = {}
local all = getScriptManager():getAllVehicleScripts()
for i = 0, all:size() - 1 do names[#names + 1] = all:get(i):getName() end
table.sort(names)
for rep = 1, 3 do for _, name in ipairs(names) do
  local veh = VL.spawn(ctx, "Base." .. name)
  if veh then
    ctx.emit({kind = "name", asked = name, got = veh:getScriptName(), parts = veh:getPartCount(), mass = veh:getMass(), init = veh:getInitialMass(), pow = veh:getEnginePower(), keys = veh:isKeysInIgnition(), curkey = tostring(veh:getCurrentKey())})
    VL.remove(veh)
  else
    ctx.emit({kind = "name_fail", asked = name})
  end
end end
