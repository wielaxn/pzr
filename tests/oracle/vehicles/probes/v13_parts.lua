-- V13: containers, doors, locks, mass, canInstallPart / canUninstallPart rules.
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
local q = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + 3, bot:getY(), 0)
-- containers
local tb = veh:getPartById("TruckBed")
local c = tb:getItemContainer()
ctx.emit({kind = "cont", id = "TruckBed", cap = c:getCapacity(), w = c:getContentsWeight(), n = c:getItems():size(), mass = veh:getMass(), init = veh:getInitialMass()})
local added = 0
for i = 1, 6 do
  local it = instanceItem("Base.Axe") c:AddItem(it) added = added + 1
  ctx.emit({kind = "cont_add", n = added, w = c:getContentsWeight(), mass = veh:getMass(), fudged = veh:getFudgedMass(), total = veh:getTotalContainerItemWeight()})
end
ctx.tick(2)
ctx.emit({kind = "cont_after_tick", w = c:getContentsWeight(), mass = veh:getMass()})
try("hasRoom axe", function() return c:hasRoomFor(q, instanceItem("Base.Axe")) end)
try("canAccessContainer", function() return veh:canAccessContainer(0, q) end)
try("trunk part container via index", function() return veh:getContainerCount() end)
-- doors and locks
for _, id in ipairs({"DoorFrontLeft", "DoorFrontRight", "DoorRearLeft", "DoorRearRight", "TrunkDoor", "EngineDoor"}) do
  local p = veh:getPartById(id)
  local d = p:getDoor()
  ctx.emit({kind = "door", id = id, open = d:isOpen(), locked = d:isLocked(), lockbroken = d:isLockBroken(), cond = p:getCondition(), installed = p:getInventoryItem() ~= nil})
end
try("toggleLockedDoor", function() return veh:toggleLockedDoor(veh:getPartById("DoorFrontLeft"), q, true) end)
try("locked after toggle", function() return veh:getPartById("DoorFrontLeft"):getDoor():isLocked() end)
try("areAllDoorsLocked", function() return veh:areAllDoorsLocked() end)
try("isAnyDoorLocked", function() return veh:isAnyDoorLocked() end)
try("canLockDoor", function() return veh:canLockDoor(veh:getPartById("DoorFrontRight"), q) end)
try("canUnlockDoor", function() return veh:canUnlockDoor(veh:getPartById("DoorFrontLeft"), q) end)
try("canOpenDoor", function() return veh:canOpenDoor(veh:getPartById("DoorFrontLeft"), q) end)
try("setTrunkLocked", function() veh:setTrunkLocked(true) return veh:isTrunkLocked() end)
for _, id in ipairs({"DoorFrontLeft", "DoorFrontRight", "DoorRearLeft", "DoorRearRight"}) do veh:getPartById(id):getDoor():setLocked(true) end
try("areAllDoorsLocked after set", function() return veh:areAllDoorsLocked() end)
try("canOpenDoor locked", function() return veh:canOpenDoor(veh:getPartById("DoorFrontLeft"), q) end)
try("canOpenDoor locked with key", function() local k = veh:createVehicleKey() q:getInventory():AddItem(k) return veh:canOpenDoor(veh:getPartById("DoorFrontLeft"), q) end)
try("canUnlockDoor with key", function() return veh:canUnlockDoor(veh:getPartById("DoorFrontLeft"), q) end)
-- install / uninstall rules
local inv = q:getInventory()
local function chk(tag, part)
  local p = veh:getPartById(part)
  local a = {tag = tag, kind = "can", part = part, installed = p:getInventoryItem() ~= nil}
  pcall(function() a.canInstall = veh:canInstallPart(q, p) end)
  pcall(function() a.canUninstall = veh:canUninstallPart(q, p) end)
  pcall(function() a.skill = tostring(p:getMechanicSkillInstaller()) end)
  ctx.emit(a)
end
for lvl = 0, 10, 2 do
  q:setPerkLevelDebug(Perks.Mechanics, lvl)
  ctx.emit({kind = "perk", level = lvl, got = q:getPerkLevel(Perks.Mechanics)})
  chk("skill " .. lvl .. " no tools", "Muffler")
  chk("skill " .. lvl .. " no tools", "DoorFrontLeft")
  chk("skill " .. lvl .. " no tools", "TireFrontLeft")
end
