-- V29: the 13 type names: which vehicle each spawn gives (many spawns), and how often a fresh spawn has the key in the ignition (all spawns counted).
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local names = {"CarLightsPolice", "PickUpVanBuilder", "PickUpVanLightsCarpenter", "PickUpVanLightsPolice", "PickUpVanMetalworker", "RaceCarBurnt", "StepVan_Mechanic",
  "VanBuilder", "VanCarpenter", "VanGardener", "VanMechanic", "VanMetalworker", "VanSeats_Mural", "CarNormal", "VanMail", "SmallCar"}
for _, name in ipairs(names) do
  local got = {}
  for rep = 1, 60 do
    local veh = VL.spawn(ctx, "Base." .. name)
    if veh then
      local g = veh:getScriptName()
      got[g] = (got[g] or 0) + 1
      ctx.emit({kind = "alias1", asked = name, got = g, keys = veh:isKeysInIgnition()})
      VL.remove(veh)
    end
    if rep % 10 == 0 then ctx.tick(1) end
  end
  ctx.emit({kind = "alias", asked = name, got = got})
end
