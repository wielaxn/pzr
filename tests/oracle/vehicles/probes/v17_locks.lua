-- V17: door and trunk lock rules: canOpen/canLock/canUnlock by lock state, key in inventory, wrong key, window state, door installed.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local bot = ctx.player()
local function ask(f) local ok, v = pcall(f) if ok then return v and true or false end return "err" end
local veh = VL.spawn(ctx, "Base.CarNormal")
local other = VL.spawn(ctx, "Base.CarNormal", 10)
ctx.tick(2)
local q = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), veh:getX() + 2, veh:getY() + 2, 0)
local function keys(which)
  q:getInventory():clear()
  if which == "own" then q:getInventory():AddItem(veh:createVehicleKey()) end
  if which == "other" then q:getInventory():AddItem(other:createVehicleKey()) end
  if which == "own_ring" then local ring = instanceItem("Base.KeyRing") q:getInventory():AddItem(ring) pcall(function() ring:getInventory():AddItem(veh:createVehicleKey()) end) end
end
local doors = {"DoorFrontLeft", "DoorFrontRight", "DoorRearLeft", "DoorRearRight", "TrunkDoor", "EngineDoor"}
for _, id in ipairs(doors) do
  local part = veh:getPartById(id)
  local d = part:getDoor()
  for _, lock in ipairs({false, true}) do
    for _, key in ipairs({"none", "own", "other", "own_ring"}) do
      for _, winstate in ipairs({"intact", "broken", "open"}) do
        d:setLocked(lock)
        keys(key)
        local wp = veh:getPartById(({DoorFrontLeft = "WindowFrontLeft", DoorFrontRight = "WindowFrontRight", DoorRearLeft = "WindowRearLeft", DoorRearRight = "WindowRearRight"})[id] or "Windshield")
        local saved = wp:getCondition()
        local w = wp:getWindow()
        if winstate == "broken" then wp:setCondition(0) end
        if winstate == "open" and w then w:setOpen(true) end
        local t = {kind = "lock", door = id, locked = lock, key = key, window = winstate, open = d:isOpen(), installed = part:getInventoryItem() ~= nil}
        t.canOpen = ask(function() return veh:canOpenDoor(part, q) end)
        t.canLock = ask(function() return veh:canLockDoor(part, q) end)
        t.canUnlock = ask(function() return veh:canUnlockDoor(part, q) end)
        local before = d:isLocked()
        pcall(function() veh:toggleLockedDoor(part, q, not lock) end)
        t.afterToggle = d:isLocked()
        ctx.emit(t)
        d:setLocked(lock)
        wp:setCondition(saved) if w then w:setOpen(false) end
      end
    end
  end
end
-- hotwired and door condition 0
local part = veh:getPartById("DoorFrontRight")
part:getDoor():setLocked(true)
keys("none")
pcall(function() veh:setHotwired(true) end)
ctx.emit({kind = "lock_hot", canOpen = ask(function() return veh:canOpenDoor(part, q) end), canUnlock = ask(function() return veh:canUnlockDoor(part, q) end)})
veh:setHotwired(false)
part:setCondition(0)
keys("own")
ctx.emit({kind = "lock_cond0", canOpen = ask(function() return veh:canOpenDoor(part, q) end), canUnlock = ask(function() return veh:canUnlockDoor(part, q) end), locked = part:getDoor():isLocked(), installed = part:getInventoryItem() ~= nil})
-- trunk
veh:setTrunkLocked(true)
keys("none") ctx.emit({kind = "trunk", locked = veh:isTrunkLocked(), key = "none"})
veh:setTrunkLocked(false) ctx.emit({kind = "trunk", locked = veh:isTrunkLocked(), key = "none"})
