-- st1: the lists of randomized stories the stock world holds, with the numbers each reports (our own harness code; joined after items_wave/probes/lib.lua).
local function rd(f) local ok, v = pcall(f); if ok then return v end return "ERR" end
local w = getWorld()
local function dump(kind, list, getters)
  local rows = {}
  for i = 0, list:size() - 1 do
    local s = list:get(i)
    local row = {i=i}
    for _, g in ipairs(getters) do row[g] = rd(function() return s[g](s) end) end
    rows[#rows + 1] = row
  end
  ctx.emit({kind=kind, n=list:size(), rows=rows})
end
local common = {"getName", "getChance", "getMinimumDays", "getMaximumDays", "isUnique", "getMinimumRooms", "isAlwaysDo", "isRat", "getDebugLine"}
dump("rb_list", w:getRandomizedBuildingList(), common)
dump("rzs_list", w:getRandomizedZoneList(), {"getName", "getChance", "getMaximumDays", "isUnique", "getMinimumWidth", "getMinimumHeight", "isRat"})
dump("rvs_list", w:getRandomizedVehicleStoryList(), {"getName", "getChance", "getMinimumDays", "getMaximumDays", "isUnique", "getMinZoneWidth", "getMinZoneHeight", "isRat"})
ctx.emit({kind="rwb", v=rd(function() return tostring(w:getRandomizedWorldBase()) end)})
local names = {"SurvivorHouseChance", "VehicleStoryChance", "ZoneStoryChance", "AnimalRanchChance", "TimeSinceApo", "RemoveStoryLoot", "RemoveZombieLoot",
  "MaximumLootedBuildingRooms", "MaximumLooted", "DaysUntilMaximumLooted", "RuralLooted", "CarSpawnRate", "LockedCar", "EnableVehicles", "GeneratorSpawning",
  "HoursForLootRespawn", "MaxItemsForLootRespawn", "SeenHoursPreventLootRespawn", "ConstructionPreventsLootRespawn", "MetaEvent", "BloodLevel", "HoursForCorpseRemoval",
  "RecentlySurvivorVehicles", "Zombies", "MaximumDiminishedLoot", "DaysUntilMaximumDiminishedLoot", "RemoveStoryLoot"}
local ov = {}
for _, n in ipairs(names) do ov[n] = rd(function() return so:getOptionByName(n):getValue() end) end
ctx.emit({kind="opts", v=ov, wa=gt:getWorldAgeHours()})
ctx.emit({kind="st1_done"})
