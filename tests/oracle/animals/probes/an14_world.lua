-- an14: animals that exist in the loaded area before the script adds any: counts by type and the zones around the bot.
local ctx = ...
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local gt = getGameTime()
local so = getSandboxOptions()
local opts = {}
for _, n in ipairs({"AnimalRanchChance", "AnimalMetaPredator", "AnimalMatingSeason", "AnimalTrackChance", "AnimalPathChance", "AnimalGrassRegrowTime", "AnimalStatsModifier", "AnimalAgeModifier", "AnimalEggHatch"}) do
  local ok, v = pcall(function() return so:getOptionByName(n):getValue() end)
  opts[n] = ok and v or "ERR"
end
ctx.tick(30)
local an = cell:getAnimals()
local counts, rows = {}, {}
for i = 0, an:size() - 1 do
  local a = an:get(i)
  local t = a:getAnimalType()
  counts[t] = (counts[t] or 0) + 1
  if #rows < 60 then
    local d = a:getData()
    rows[#rows + 1] = {type = t, x = math.floor(a:getX()), y = math.floor(a:getY()), age = d:getAge(), female = d:isFemale(), wild = tostring(pcall(function() return d:getBreed():getName() end)), zone = tostring(pcall(function() return a:getAnimalZone() ~= nil end))}
  end
end
ctx.emit({tag = "world", bot = {bx, by}, n = an:size(), counts = counts, opts = opts, month = gt:getMonth(), sample = rows})
local zones = {}
pcall(function()
  local zl = DesignationZoneAnimal.getAllZones and DesignationZoneAnimal.getAllZones() or DesignationZoneAnimal.allZones
  ctx.emit({tag = "dzones", n = zl and zl:size() or -1})
end)
-- animal zones of the meta grid near the bot
pcall(function()
  local grid = getWorld():getMetaGrid()
  local list = grid:getZonesIntersecting(bx - 150, by - 150, 0, 300, 300)
  local byType = {}
  for i = 0, list:size() - 1 do local z = list:get(i) local ty = z:getType() byType[ty] = (byType[ty] or 0) + 1 end
  ctx.emit({tag = "zones", byType = byType})
end)
-- the chunk-level animal data: virtual animals in the 5 by 5 chunks around the bot
pcall(function()
  local tot, kinds = 0, {}
  for cx = -3, 3 do for cy = -3, 3 do
    local ch = getAnimalChunk(math.floor(bx / 8) + cx, math.floor(by / 8) + cy)
    if ch then
      local v = ch:getVirtualAnimals()
      if v then for i = 0, v:size() - 1 do tot = tot + 1 end end
    end
  end end
  ctx.emit({tag = "virtual", total = tot})
end)
ctx.emit({tag = "done"})
