-- S4: bodies with unusual state (flags, ragdoll, fake dead, rot stages, mod data, burnt), animal bodies, mannequins.
local ctx = ...
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
ctx.emit({tag = "bot", x = bx, y = by, z = p:getZ()})
local function sq(dx, dy) return cell:getGridSquare(bx + dx, by + dy, 0) end
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return ok and v or nil end

local function zombie(x, y, outfit, prep)
  local l = addZombiesInOutfit(x, y, 0, 1, outfit or "Generic01", 50, false, false, false, false, false, false, 1.0)
  local z = l:get(0)
  if prep then prep(z) end
  z:setHealth(0)
  local b = IsoDeadBody.new(z, false)
  z:removeFromWorld(); z:removeFromSquare()
  return b
end
local row = 3
local col = 0
local function nextsq() col = col + 1; if col > 12 then col = 1; row = row + 2 end return bx + col, by + row end
local function zb(label, outfit, prep, post)
  try(label, function()
    local x, y = nextsq()
    local b = zombie(x, y, outfit, prep)
    if post then post(b) end
    return tostring(b)
  end)
end

zb("fall on front", nil, function(z) z:setFallOnFront(true) end)
zb("killed by fall", nil, function(z) z:setKilledByFall(true) end)
zb("both falls", nil, function(z) z:setFallOnFront(true); z:setKilledByFall(true) end)
zb("ragdoll", nil, function(z) z:setRagdollFall(true) end)
zb("fake dead", nil, function(z) z:setFakeDead(true) end)
zb("crawler", nil, function(z) z:setCrawler(true) end)
zb("reanimate time", nil, nil, function(b) b:setReanimateTime(12.5) end)
zb("death time", nil, nil, function(b) b:setDeathTime(1.25) end)
zb("age 10 h", nil, nil, function(b) b:setDeathTime(-8) end)
zb("age 90 h", nil, nil, function(b) b:setDeathTime(-88) end)
zb("age 170 h", nil, nil, function(b) b:setDeathTime(-168) end)
zb("age 230 h", nil, nil, function(b) b:setDeathTime(-228) end)
zb("age 235 h player-like", "Naked", nil, function(b) b:setDeathTime(-238) end)
zb("burn", nil, nil, function(b) b:Burn() end)
zb("mod data", nil, nil, function(b) b:getModData().tag = "x"; b:getModData().n = 3; b:getModData().nest = {a = true} end)
zb("angle", nil, nil, function(b) b:setForwardDirectionAngle(1.0) end)
zb("hook", nil, nil, function(b) b:setOnHook(true) end)
zb("hands", "Police", function(z) local it = z:getInventory():AddItem("Base.Pistol"); z:setPrimaryHandItem(it) end)
zb("attached", "Police", function(z) local it = z:getInventory():AddItem("Base.Crowbar"); z:setAttachedItem("Belt Left", it) end)
zb("lots of items", "Generic01", function(z) for i = 1, 30 do z:getInventory():AddItem("Base.Nails") end; z:getInventory():AddItem("Base.Bag_ALICEpack") end)
zb("bag with contents", "Generic01", function(z) local bag = z:getInventory():AddItem("Base.Bag_DuffelBag"); z:setClothingItem_Back(bag); bag:getInventory():AddItem("Base.Apple"); bag:getInventory():AddItem("Base.Hammer") end)
zb("female naked", "Naked")
zb("blood on", "Generic01", function(z) z:addBlood(BloodBodyPartType.Torso_Upper, true, true, true); z:addDirt(BloodBodyPartType.Hand_L, 5, true) end)

-- player bodies
local function playerBody(label, prep, post)
  try(label, function()
    local x, y = nextsq()
    local pl = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), x + 0.5, y + 0.5, 0)
    if prep then prep(pl) end
    pl:setHealth(0)
    local b = IsoDeadBody.new(pl, false)
    if post then post(b) end
    return tostring(b)
  end)
end
playerBody("player plain")
playerBody("player ragdoll", function(pl) pl:setRagdollFall(true) end)

-- animals
local animals = {{"cow", 0}, {"cow", 1}, {"pig"}, {"sheep"}, {"chicken"}, {"rabbit"}, {"deer"}, {"raccoon"}, {"rat"}, {"turkey"}, {"mouse"}}
local kinds = {"cow", "bull", "cowcalf", "sow", "boar", "piglet", "ewe", "ram", "lamb", "hen", "cockerel", "chick", "rabdoe", "rabbuck", "rabkitten", "doe", "buck", "fawn", "raccoonsow", "raccoonboar", "raccoonkit", "rat", "ratfemale", "ratbaby", "turkeyhen", "gobblers", "turkeypoult", "mouse", "mousefemale", "mousepups"}
for _, kind in ipairs(kinds) do
  try("animal " .. kind, function()
    local x, y = nextsq()
    local d = AnimalDefinitions.getDef(kind)
    local br = d:getBreeds():get(0)
    local a = addAnimal(cell, x + 0.5, y + 0.5, 0, kind, br)
    a:setHealth(0)
    local b = IsoDeadBody.new(a, false)
    return tostring(b) .. " isAnimal=" .. tostring(b:isAnimal())
  end)
end
try("animal skeleton", function()
  local x, y = nextsq()
  local d = AnimalDefinitions.getDef("cow")
  local a = addAnimal(cell, x + 0.5, y + 0.5, 0, "cow", d:getBreeds():get(1), true)
  a:setHealth(0)
  local b = IsoDeadBody.new(a, false)
  return tostring(b)
end)
try("animal rot", function()
  local x, y = nextsq()
  local d = AnimalDefinitions.getDef("ewe")
  local a = addAnimal(cell, x + 0.5, y + 0.5, 0, "ewe", d:getBreeds():get(0))
  a:setHealth(0)
  local b = IsoDeadBody.new(a, false)
  b:changeRotStage(2)
  return tostring(b)
end)
for i, age in ipairs({-8, -88, -168, -228}) do
  try("animal age " .. age, function()
    local x, y = nextsq()
    local d = AnimalDefinitions.getDef("hen")
    local a = addAnimal(cell, x + 0.5, y + 0.5, 0, "hen", d:getBreeds():get(0))
    a:setHealth(0)
    local b = IsoDeadBody.new(a, false)
    b:setDeathTime(age)
    return tostring(b)
  end)
end

-- mannequins
local mq = {"MaleWhite01M", "FemaleBlack01F", "MannequinSkeleton01M", "MannequinScarecrow01M", "MannequinSWATM", "WizardM", "FrogmanM", "FemaleLeatherF"}
local mrow = by - 6
for i, name in ipairs(mq) do
  try("mannequin " .. name, function()
    local s = cell:getGridSquare(bx + i, mrow, 0)
    local spriteName = (string.sub(name, -1) == "F") and "location_shop_mall_01_65" or "location_shop_mall_01_68"
    local m = IsoMannequin.new(cell, s, getSprite(spriteName))
    m:setMannequinScriptName(name)
    s:AddSpecialObject(m)
    return tostring(m)
  end)
end
try("mannequin dressed", function()
  local s = cell:getGridSquare(bx + 10, mrow, 0)
  local m = IsoMannequin.new(cell, s, getSprite("location_shop_mall_01_68"))
  m:setMannequinScriptName("MaleWhite01M")
  s:AddSpecialObject(m)
  local c = m:getContainer()
  c:AddItem("Base.Hat_BaseballCap"); c:AddItem("Base.Tshirt_DefaultTEXTURE"); c:AddItem("Base.Hammer")
  return tostring(m) .. " " .. tostring(c)
end)
try("mannequin rotated", function()
  local s = cell:getGridSquare(bx + 11, mrow, 0)
  local m = IsoMannequin.new(cell, s, getSprite("location_shop_mall_01_68"))
  m:setMannequinScriptName("MaleBlack01M")
  s:AddSpecialObject(m)
  m:rotate(IsoDirections.SE)
  return tostring(m)
end)

ctx.tick(600)
local total, mans = 0, 0
for dx = -2, 16 do for dy = -8, 30 do
  local s = sq(dx, dy)
  if s then
    total = total + s:getStaticMovingObjects():size()
    for k = 0, s:getObjects():size() - 1 do if instanceof(s:getObjects():get(k), "IsoMannequin") then mans = mans + 1 end end
  end
end end
ctx.emit({tag = "counts", bodies = total, mannequins = mans})
ctx.tick(30)
ctx.emit({tag = "done"})
