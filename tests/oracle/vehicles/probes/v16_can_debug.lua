local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local bot = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local veh = VL.spawn(ctx, "Base.CarNormal")
ctx.tick(2)
local q = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), veh:getX() + 2, veh:getY() + 2, 0)
q:learnRecipe("Basic Mechanics")
q:setPerkLevelDebug(Perks.Mechanics, 8)
local w = instanceItem("Base.Wrench") q:getInventory():AddItem(w) q:setPrimaryHandItem(w)
local p = veh:getPartById("Muffler")
try("recipe known", function() return q:isRecipeActuallyKnown("Basic Mechanics") end)
try("perk", function() return q:getPerkLevel(Perks.Mechanics) end)
try("canUninstall", function() return veh:canUninstallPart(q, p) end)
try("canInstall", function() return veh:canInstallPart(q, p) end)
try("Vehicles global", function() return type(Vehicles) end)
try("UninstallTest", function() return Vehicles.UninstallTest.Default(p, q) end)
try("InstallTest on installed", function() return Vehicles.InstallTest.Default(p, q) end)
try("area", function() return p:getArea() end)
try("mech area", function() return p:getMechanicArea() end)
try("isInArea", function() return veh:isInArea(p:getArea(), q) end)
try("getUseablePart", function() return tostring(veh:getUseablePart(q)) end)
try("part inventory item", function() return tostring(p:getInventoryItem()) end)
try("getMechanicSkillInstaller", function() return p:getMechanicSkillInstaller() end)
try("checkHaveElectricity", function() return veh:checkHaveElectricity() end)
local ac
try("areaCenter", function() ac = veh:getAreaCenter(p:getMechanicArea()) return tostring(ac) .. " " .. ac:getX() .. "," .. ac:getY() end)
try("vehicle xy", function() return veh:getX() .. "," .. veh:getY() end)
for _, area in ipairs({"Under", "TruckBed", "Engine", "Back"}) do
  local c = veh:getAreaCenter(area)
  if c then
    q:setX(c:getX()) q:setY(c:getY())
    try("at " .. area .. " isInArea Under", function() return veh:isInArea("Under", q) end)
    try("at " .. area .. " isInArea own", function() return veh:isInArea(area, q) end)
    try("at " .. area .. " canUninstall", function() return veh:canUninstallPart(q, p) end)
  end
end
-- try with the part uninstalled
local item = p:getInventoryItem()
p:setInventoryItem(nil)
q:getInventory():AddItem(instanceItem("Base.ModernCarMuffler1"))
try("canInstall after removal", function() return veh:canInstallPart(q, p) end)
try("InstallTest after removal", function() return Vehicles.InstallTest.Default(p, q) end)
