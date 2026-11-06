-- S5: object classes with no example in the first golden worlds: jukebox, trap, broken glass, charger, fire, stacked washer-dryer,
-- butcher hook, animal track, and mannequins with a script set after placement. Then the server saves on quit.
local ctx = ...
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
ctx.emit({tag = "bot", x = bx, y = by, z = p:getZ()})
local function sq(dx, dy) return cell:getGridSquare(bx + dx, by + dy, 0) end
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
local n = 0
local function nextsq() n = n + 1; return sq(n, 4) end

try("jukebox", function() local s = nextsq(); local o = IsoJukebox.new(cell, s, getSprite("location_entertainment_01_16")); s:AddSpecialObject(o); return tostring(o) end)
try("broken glass", function() local s = nextsq(); local o = IsoBrokenGlass.new(cell); o:setSquare(s); s:AddTileObject(o); return tostring(o) end)
try("trap", function()
  local s = nextsq()
  local w = instanceItem("Base.TrapMouse")
  local o = IsoTrap.new(p, w, cell, s)
  s:AddTileObject(o)
  return tostring(o)
end)
try("trap2", function()
  local s = nextsq()
  local w = instanceItem("Base.PipeBomb")
  local o = IsoTrap.new(w, cell, s)
  s:AddTileObject(o)
  return tostring(o)
end)
try("charger", function()
  local s = nextsq()
  local it = instanceItem("Base.CarBatteryCharger")
  local o = IsoCarBatteryCharger.new(it, cell, s)
  s:AddSpecialObject(o)
  return tostring(o)
end)
try("fire", function() local s = nextsq(); local o = IsoFire.new(cell, s); s:AddTileObject(o); return tostring(o) end)
try("fire2", function() local s = nextsq(); IsoFireManager.StartFire(cell, s, true, 100, 500); return "ok" end)
try("stacked washer-dryer", function()
  local s = nextsq()
  local o = IsoStackedWasherDryer.new(cell, s, getSprite("appliances_laundry_01_4"))
  s:AddSpecialObject(o)
  return tostring(o)
end)
try("combined washer-dryer", function()
  local s = nextsq()
  local o = IsoCombinationWasherDryer.new(cell, s, getSprite("appliances_laundry_01_0"))
  s:AddSpecialObject(o)
  return tostring(o)
end)
try("butcher hook", function() local s = nextsq(); local o = IsoButcherHook.new(s); return tostring(o) end)
try("animal track", function()
  local s = nextsq()
  local t = AnimalTracks.new()
  return tostring(t)
end)
try("pushable", function() local s = nextsq(); local o = IsoPushableObject.new(cell, s, getSprite("trashcontainers_01_16")); return tostring(o) end)
try("wheelie bin", function() local s = nextsq(); local o = IsoWheelieBin.new(cell, bx + n, by + 4); return tostring(o) end)
try("radio", function() local s = nextsq(); local o = IsoRadio.new(cell, s, getSprite("appliances_radio_01_0")); s:AddSpecialObject(o); return tostring(o) end)
try("television", function() local s = nextsq(); local o = IsoTelevision.new(cell, s, getSprite("appliances_television_01_0")); s:AddSpecialObject(o); return tostring(o) end)
try("barbecue", function() local s = nextsq(); local o = IsoBarbecue.new(cell, s, getSprite("appliances_cooking_01_36")); s:AddSpecialObject(o); return tostring(o) end)
try("compost", function() local s = nextsq(); local o = IsoCompost.new(cell, s, getSprite("camping_01_19")); s:AddSpecialObject(o); return tostring(o) end)
try("feeding trough", function() local s = sq(n, 6); local o = IsoFeedingTrough.new(s, "location_farm_accesories_01_0", nil); return tostring(o) end)
try("curtain", function() local s = nextsq(); local o = IsoCurtain.new(cell, s, getSprite("fixtures_windows_curtains_01_0"), true, true); s:AddSpecialObject(o); return tostring(o) end)
try("tree", function() local s = nextsq(); local o = IsoTree.new(cell, s, "vegetation_trees_01_8"); s:AddTileObject(o); return tostring(o) end)

-- mannequins: set the script after the object is in the world
local scripts = {"MannequinSkeleton01M", "MannequinScarecrow01M", "MannequinSWATM", "WizardM", "FrogmanM", "FemaleLeatherF", "FemaleBlack01F", "MaleBlack01M", "MaleLeatherM", "CommandoIanM"}
local mq = {}
for i, name in ipairs(scripts) do
  try("mannequin " .. name, function()
    local s = cell:getGridSquare(bx + i, by - 6, 0)
    local female = string.sub(name, -1) == "F"
    local m = IsoMannequin.new(cell, s, getSprite(female and "location_shop_mall_01_65" or "location_shop_mall_01_68"))
    s:AddSpecialObject(m)
    mq[#mq + 1] = {m, name}
    return tostring(m)
  end)
end
ctx.tick(5)
for _, e in ipairs(mq) do
  try("script " .. e[2], function() e[1]:setMannequinScriptName(e[2]); return e[1]:getMannequinScriptName() .. " pose=" .. tostring(e[1]:getPose()) end)
end
try("rotate", function() mq[1][1]:rotate(IsoDirections.W); mq[2][1]:rotate(IsoDirections.N); mq[3][1]:rotate(IsoDirections.E); return "ok" end)
ctx.tick(60)
ctx.emit({tag = "done"})
