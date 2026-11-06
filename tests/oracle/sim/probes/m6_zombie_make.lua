-- M6: how a script makes a zombie next to the scenario player.
local ctx = ...
local bot = ctx.player()
local x, y = bot:getX(), bot:getY()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local ok, zl = try("addZombiesInOutfit", function() return addZombiesInOutfit(x + 3, y, 0, 1, "", 50, false, false, false, false, false, false, 1.0) end)
if ok and zl then
  try("size", function() return zl:size() end)
  try("get0", function() return zl:get(0) end)
end
try("zombielist", function() return getCell():getZombieList():size() end)
try("IsoZombie.new", function() local z = IsoZombie.new(getCell()) return tostring(z) end)
local zz
try("IsoZombie.new2", function() zz = IsoZombie.new(getCell()) zz:setX(x + 3) zz:setY(y) zz:setZ(0) return zz:getX() end)
try("zz sq", function() return tostring(zz:getCurrentSquare()) end)
try("crit with new zombie", function()
  local q = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), x + 2, y, 0)
  local w = instanceItem("Base.BaseballBat") q:setPrimaryHandItem(w)
  return q:calculateCritChance(zz) end)
try("health", function() return zz:getHealth() end)
