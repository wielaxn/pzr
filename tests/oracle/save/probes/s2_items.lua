-- S2: items in many states, objects with state, a dead body, zombies, floor blood; then the server saves on quit.
local ctx = ...
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local function sq(dx, dy) return cell:getGridSquare(bx + dx, by + dy, 0) end
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return ok and v or nil end

local function crate(dx, dy, name)
  local s = sq(dx, dy)
  local o = IsoObject.new(cell, s, "furniture_storage_01_16")
  local c = ItemContainer.new(name or "crate", s, o)
  c:setCapacity(50)
  o:setContainer(c)
  s:AddSpecialObject(o)
  return c, o
end

local c1, o1 = crate(3, -3, "crate")
try("food", function()
  local a = c1:AddItem("Base.Apple"); a:setAge(5.5)
  local b = c1:AddItem("Base.TinnedBeans"); b:setCooked(true); b:setHungChange(-0.2); b:setCalories(120)
  local m = c1:AddItem("Base.Steak"); m:setCooked(true); m:setBurnt(true); m:setFrozen(true); m:setHeat(1.5)
  c1:AddItem("Base.Apple"); c1:AddItem("Base.Apple")   -- identical stack members
  return "ok"
end)
try("clothing", function()
  local sh = c1:AddItem("Base.Hat_Police"); sh:setBloodLevel(0.5); sh:setDirtyness(40); sh:setWetness(20)
  sh:setCondition(5)
  local j = c1:AddItem("Base.Hat_BaseballCap_Police"); j:setColorRed(0.5); j:setColorGreen(0.2); j:setColorBlue(0.9)
  return "ok"
end)
try("weapon", function()
  local w = c1:AddItem("Base.HuntingRifle"); w:setCondition(3); w:setMaxDamage(2.0)
  local part = instanceItem("Base.x4Scope"); w:attachWeaponPart(part)
  local ba = c1:AddItem("Base.BaseballBat"); ba:setCondition(2)
  return "ok"
end)
try("bag", function()
  local bag = c1:AddItem("Base.Bag_DuffelBag")
  local inv = bag:getInventory()
  inv:AddItem("Base.Nails"); inv:AddItem("Base.Nails"); inv:AddItem("Base.Hammer")
  local inner = inv:AddItem("Base.Bag_Police"); inner:getInventory():AddItem("Base.Pencil")
  return "ok"
end)
try("misc", function()
  local k = c1:AddItem("Base.Key1"); k:setKeyId(4242)
  local lit = c1:AddItem("Base.BookCarpentry1"); lit:setAlreadyReadPages(10)
  local wm = c1:AddItem("Base.AlarmClock2"); wm:setAlarmSet(true); wm:setHour(6)
  local n = c1:AddItem("Base.Pen"); n:setName("My special pen"); n:setFavorite(true); n:getModData().note = "x"; n:getModData().num = 2.5; n:getModData().flag = true; n:getModData().nest = {a = 1, b = "two"}
  c1:AddItem("Base.Nails"); c1:AddItem("Base.Nails")
  return "ok"
end)
try("radio", function()
  local r = c1:AddItem("Base.RadioBlack"); return tostring(r)
end)
try("map", function() local m = c1:AddItem("Base.MuldraughMap"); return tostring(m) end)
try("generic items", function()
  local names = {"Base.Bandage","Base.Pills","Base.Battery","Base.Rope","Base.Money","Base.Candle","Base.Matches","Base.Lighter","Base.Torch","Base.WaterBottleFull","Base.Pop","Base.Bread","Base.Banana","Base.Crowbar","Base.Hat_BaseballCap","Base.Jeans","Base.Shoes_Black","Base.Bag_ALICEpack","Base.Pocketwatch","Base.Needle"}
  for _, n in ipairs(names) do pcall(function() c1:AddItem(n) end) end
  return "ok"
end)

-- objects with state
try("thumpable with mod data", function()
  local s = sq(4, -3)
  local t = IsoThumpable.new(cell, s, "carpentry_02_56", false, {})
  t:setIsContainer(true)
  local cc = ItemContainer.new("crate", s, t); t:setContainer(cc); cc:AddItem("Base.Hammer")
  t:getModData().owner = "me"; t:getModData().count = 3
  t:setMaxHealth(300); t:setHealth(120)
  s:AddSpecialObject(t)
  s:getModData().squareTag = "hello"
  return "ok"
end)
try("door with key", function()
  local s = sq(5, -3)
  local d = IsoDoor.new(cell, s, "fixtures_doors_01_8", true)
  d:setKeyId(777); d:setLockedByKey(true); d:setLocked(true)
  s:AddSpecialObject(d)
  return "ok"
end)
try("barricaded window", function()
  local s = sq(6, -3)
  local w = IsoWindow.new(cell, s, getSprite("fixtures_windows_01_8"), false)
  s:AddSpecialObject(w)
  local b = IsoBarricade.AddBarricadeToObject(w, true)
  if b then b:addPlank(p, instanceItem("Base.Plank")) end
  return tostring(b)
end)
try("stove and generator", function()
  local s = sq(7, -3)
  local st = IsoStove.new(cell, s, getSprite("appliances_cooking_01_0")); s:AddSpecialObject(st)
  local s2 = sq(8, -3)
  local g = IsoGenerator.new(instanceItem("Base.Generator"), cell, s2); g:setFuel(7.5); g:setCondition(66)
  return "ok"
end)
try("fireplace", function()
  local s = sq(9, -3)
  local f = IsoFireplace.new(cell, s, getSprite("fixtures_fireplaces_01_0")); s:AddSpecialObject(f)
  return "ok"
end)
try("light switch", function()
  local s = sq(10, -3)
  local l = IsoLightSwitch.new(cell, getSprite("lighting_indoor_01_0"), s, 0); s:AddSpecialObject(l)
  return "ok"
end)
try("wall blood", function()
  local s = sq(3, -2)
  local o = IsoObject.new(cell, s, "walls_exterior_wooden_01_40")
  s:AddSpecialObject(o)
  o:setOverlaySprite("overlay_blood_wall_01_0")
  o:addAttachedAnimSpriteByName("overlay_graffiti_wall_01_0")
  return "ok"
end)
try("floor blood", function()
  local s = sq(3, -1)
  s:getChunk():addBloodSplat(s:getX() + 0.5, s:getY() + 0.5, 0, 3)
  return "ok"
end)
try("zombies and body", function()
  local zs = addZombiesInOutfit(bx + 2, by + 4, 0, 3, "", 50)
  local n = zs and zs:size() or -1
  local z = zs:get(0)
  z:setHealth(0); z:Kill(p)
  return "n=" .. n
end)
ctx.tick(60)
try("body count", function()
  local c = 0
  for dx = -4, 8 do for dy = 2, 8 do
    local s = sq(dx, dy)
    if s then c = c + s:getStaticMovingObjects():size() end
  end end
  return c
end)
ctx.tick(100)
ctx.emit({tag = "done"})
