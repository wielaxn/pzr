-- zw2: weapons attached to the real zombies the world makes (population manager), read after the first load. Run with the stock population
-- (--sandbox 'ZombieConfig={ PopulationMultiplier = 1.0, PopulationStartMultiplier = 1.0, PopulationPeakMultiplier = 1.0 }' --sandbox Zombies=4) and
-- --sandbox 'ZombieLore={ ChanceOfAttachedWeapon = 100 }'.
local function rd(f) local ok, v = pcall(f); if ok then return v end return nil end
ctx.tick(120)
local zl = cell:getZombieList()
local rows = {}
for i = 0, zl:size() - 1 do
  local z = zl:get(i)
  local ai = rd(function() return z:getAttachedItems() end)
  local items = {}
  for k = 0, (ai and ai:size() or 0) - 1 do
    local a = ai:get(k)
    items[#items + 1] = {t=rd(function() return a:getItem():getFullType() end), loc=rd(function() return a:getLocation() end)}
  end
  rows[#rows + 1] = {outfit=rd(function() return z:getOutfitName() end), items=items, x=math.floor(z:getX()), y=math.floor(z:getY())}
end
ctx.emit({kind="zw2", n=zl:size(), chance=rd(function() return so:getOptionByName("ZombieLore.ChanceOfAttachedWeapon"):getValue() end), wa=gt:getWorldAgeHours(), rows=rows})
ctx.emit({kind="zw2_done"})
