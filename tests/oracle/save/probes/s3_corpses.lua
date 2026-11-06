-- S3: dead bodies of many kinds on squares next to the bot; then the server saves on quit.
-- Zombies are made with addZombiesInOutfit (needs the sandbox option Zombies other than 6), killed, and turned into bodies with IsoDeadBody.new.
local ctx = ...
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
ctx.emit({tag = "bot", x = bx, y = by, z = p:getZ()})
local function sq(dx, dy) return cell:getGridSquare(bx + dx, by + dy, 0) end
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
local made = {}
local function note(kind, b, extra) made[#made + 1] = kind; ctx.emit({made = kind, body = tostring(b), extra = extra}) end

-- 1. zombie bodies with outfits, female and male, one body per square along a row
local outfits = {"Generic01", "Police", "Fireman", "Farmer", "Doctor", "Naked", "Survivalist", "Ghillie", "Biker", "Bandit", "Camper", "Postal", "Waiter_Diner", "Foreman", "ConstructionWorker", "Ranger"}
local function zombieBody(x, y, outfit, female, flags)
  local l = addZombiesInOutfit(x, y, 0, 1, outfit, female, flags.crawler or false, false, false, false, false, false, 1.0)
  if l:size() == 0 then return nil end
  local z = l:get(0)
  if flags.items then
    local inv = z:getInventory()
    for _, it in ipairs(flags.items) do pcall(function() inv:AddItem(it) end) end
  end
  z:setHealth(0)
  local b = IsoDeadBody.new(z, flags.fall or false)
  z:removeFromWorld(); z:removeFromSquare()
  return b
end
for i, o in ipairs(outfits) do
  try("zombie " .. o, function()
    local b = zombieBody(bx + i, by + 3, o, (i % 2) * 100, {})
    note("zombie " .. o, b)
    return tostring(b)
  end)
end
-- 2. zombie bodies with items in the body container
for i = 1, 4 do
  try("zombie items " .. i, function()
    local items = {{"Base.Hammer", "Base.Apple"}, {"Base.Nails", "Base.Nails", "Base.Bandage"}, {"Base.Pistol", "Base.Bullets9mm"}, {"Base.Bag_DuffelBag"}}
    local b = zombieBody(bx + i, by + 5, "Generic01", 50, {items = items[i]})
    note("zombie with items " .. i, b)
    return tostring(b)
  end)
end
-- 3. crawler and fell-on-front and several bodies on one square
try("crawler", function() local b = zombieBody(bx + 1, by + 7, "Generic01", 50, {crawler = true}); note("crawler", b); return tostring(b) end)
try("fall", function() local b = zombieBody(bx + 2, by + 7, "Generic01", 50, {fall = true}); note("fell on front", b); return tostring(b) end)
for k = 1, 3 do
  try("stack " .. k, function() local b = zombieBody(bx + 4, by + 7, "Police", 0, {}); note("stack " .. k, b); return tostring(b) end)
end
ctx.tick(20)
-- 4. a player body: scenario player with items worn and carried
try("player body", function()
  local pl = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), bx + 6, by + 7, 0)
  local inv = pl:getInventory()
  inv:AddItem("Base.Hammer"); inv:AddItem("Base.Apple"); inv:AddItem("Base.WaterBottleFull")
  local hat = inv:AddItem("Base.Hat_BaseballCap"); pl:setWornItem(hat:getBodyLocation(), hat)
  local shirt = inv:AddItem("Base.Tshirt_DefaultTEXTURE"); pl:setWornItem(shirt:getBodyLocation(), shirt)
  local bag = inv:AddItem("Base.Bag_DuffelBag"); pl:setClothingItem_Back(bag)
  local bat = inv:AddItem("Base.BaseballBat"); pl:setPrimaryHandItem(bat)
  pl:setHealth(0)
  local b = IsoDeadBody.new(pl, false)
  note("player", b)
  return tostring(b)
end)
try("player body 2", function()
  local pl = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), bx + 7, by + 7, 0)
  pl:getInventory():AddItem("Base.Axe")
  local b = IsoDeadBody.new(pl, true)
  note("player fell", b)
  return tostring(b)
end)
-- 5. random dead bodies
for i = 1, 3 do
  try("random " .. i, function() local b = createRandomDeadBody(sq(i, 9), 5); note("random", b); return tostring(b) end)
end
ctx.tick(20)
local total = 0
for dx = -2, 14 do for dy = 0, 12 do
  local s = sq(dx, dy)
  if s then
    local n = s:getStaticMovingObjects():size()
    if n > 0 then total = total + n; ctx.emit({body = true, dx = dx, dy = dy, n = n, first = tostring(s:getStaticMovingObjects():get(0))}) end
  end
end end
ctx.emit({tag = "bodies", n = total, made = #made})
ctx.tick(50)
ctx.emit({tag = "done"})
