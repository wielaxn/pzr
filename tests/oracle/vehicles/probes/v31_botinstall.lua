-- V31: can the connected bot (a real player object) uninstall / install a part? Skill, recipe, tools given; the bot stands where it is, the vehicle is placed beside it.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local bot = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local veh = VL.spawn(ctx, "Base.CarNormal", 1)
ctx.tick(2)
try("bot xy", function() return bot:getX() .. "," .. bot:getY() .. " veh " .. veh:getX() .. "," .. veh:getY() end)
try("learn", function() bot:learnRecipe("Basic Mechanics") return bot:isRecipeActuallyKnown("Basic Mechanics") end)
try("perk", function() bot:setPerkLevelDebug(Perks.Mechanics, 8) return bot:getPerkLevel(Perks.Mechanics) end)
local w = instanceItem("Base.Wrench") bot:getInventory():AddItem(w) bot:setPrimaryHandItem(w)
local sd = instanceItem("Base.Screwdriver") bot:getInventory():AddItem(sd) bot:setSecondaryHandItem(sd)
for _, id in ipairs({"Muffler", "Battery", "Radio", "HeadlightLeft", "Windshield", "DoorFrontLeft", "GasTank"}) do
  local p = veh:getPartById(id)
  try(id .. " canUninstall (bot)", function() return veh:canUninstallPart(bot, p) end)
  try(id .. " canInstall (bot)", function() return veh:canInstallPart(bot, p) end)
end
-- the server-side command handlers shipped with the game
try("Commands table", function() return type(Commands) end)
try("Commands.vehicle", function() return Commands and type(Commands.vehicle) end)
try("vehicle commands list", function() local t = {} if Commands and Commands.vehicle then for k in pairs(Commands.vehicle) do t[#t + 1] = k end table.sort(t) end return table.concat(t, ",") end)
