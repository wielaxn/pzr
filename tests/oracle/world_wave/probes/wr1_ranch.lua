-- wr1: animals and zones around a spawn point chosen by the run (--server-ini 'SpawnPoint = "x,y,0"'): the zone types of the loaded area, animals and virtual animals by kind.
local mg = getWorld():getMetaGrid()
ctx.emit({kind = "r_bot", x = px, y = py})
ctx.tick(60)
local zones = {}
local R = 60
for dx = -R, R, 4 do for dy = -R, R, 4 do
  local ok, z = pcall(function() return mg:getZoneAt(px + dx, py + dy, 0) end)
  if ok and z then
    local ty = "?"
    pcall(function() ty = tostring(z:getType()) end)
    zones[ty] = (zones[ty] or 0) + 1
  end
end end
local zs = {}
for k, v in pairs(zones) do zs[#zs + 1] = k .. "=" .. v end
table.sort(zs)
ctx.emit({kind = "r_zones", v = table.concat(zs, " ")})
local function census(tag)
  local an = cell:getAnimals()
  local c, pos = {}, {}
  for i = 0, an:size() - 1 do
    local a = an:get(i)
    local t = tostring(a:getAnimalType())
    c[t] = (c[t] or 0) + 1
    if #pos < 12 then pos[#pos + 1] = t .. "@" .. math.floor(a:getX()) .. "," .. math.floor(a:getY()) end
  end
  local parts = {}
  for k, v in pairs(c) do parts[#parts + 1] = k .. "=" .. v end
  table.sort(parts)
  ctx.emit({kind = "r_census", tag = tag, n = an:size(), v = table.concat(parts, " "), pos = table.concat(pos, " ")})
end
census("start")
-- virtual animals: chunk objects
do
  local n, withv = 0, 0
  local vtypes = {}
  local ok = pcall(function()
    for cx = math.floor((px - R) / 8), math.floor((px + R) / 8) do for cy = math.floor((py - R) / 8), math.floor((py + R) / 8) do
      local ch = getAnimalChunk(cx * 8, cy * 8)
      if ch then
        n = n + 1
        if n == 1 then ctx.emit({kind = "r_chunk_methods", v = methods(ch):sub(1, 1500)}) end
        local okv, list = pcall(function() return ch:getVirtualAnimals() end)
        if okv and list and list.size and list:size() > 0 then
          withv = withv + 1
          for i = 0, list:size() - 1 do
            local va = list:get(i)
            local t = "?"
            pcall(function() t = tostring(va:getAnimalType()) end)
            vtypes[t] = (vtypes[t] or 0) + 1
          end
        end
      end
    end end
  end)
  local parts = {}
  for k, v in pairs(vtypes) do parts[#parts + 1] = k .. "=" .. v end
  ctx.emit({kind = "r_virtual", ok = ok, chunks = n, with_virtual = withv, types = table.concat(parts, " ")})
end
-- the options and what the definitions say about wild groups
for _, name in ipairs({"AnimalRanchChance", "AnimalMetaPredator", "AnimalTrackChance", "AnimalPathChance", "AnimalMatingSeason"}) do
  pcall(function() ctx.emit({kind = "r_opt", name = name, v = tostring(optget(name))}) end)
end
-- let the world run 3 game hours (one hour per update) and look again
for h = 1, 3 do
  local t = gt:getTimeOfDay() + 1
  if t >= 24 then t = t - 24 end
  gt:setTimeOfDay(t); ctx.tick(10)
end
census("after_3_hours")
