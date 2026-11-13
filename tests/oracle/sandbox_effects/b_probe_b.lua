-- b_probe_b: part B sandbox effects, run 2. The server is started with non-default options that are read when the world or its tables are made:
--   Alarm=6, AlarmDecay=4, LockedHouses=4, WaterShut=9, ElecShut=7, ZombieLore.ChanceOfAttachedWeapon=40 (and Zombies=4, no outdoor population).
-- Sections: M map level counts (alarmed buildings, alarm decay days, locked doors and windows around the player), O options as read, A attached weapons,
-- C hold-out for crawl under vehicle and cognition (fresh zombies: none is released between spawns, so no zombie is reused with stale values).
-- Written for this project; private field names are not for specs.

local function try_call(f) local ok, v = pcall(f) if ok then return v end return "n/a" end
local function tally(t, key) t[key] = (t[key] or 0) + 1 end

for _, n in ipairs({"WaterShut", "WaterShutModifier", "ElecShut", "ElecShutModifier", "AlarmDecay", "AlarmDecayModifier", "Alarm", "LockedHouses",
                    "ZombieLore.ChanceOfAttachedWeapon"}) do
  local ok, v = pcall(function() return optget(n) end)
  ctx.emit({kind = "opt0", name = n, ok = ok, v = tostring(v)})
end

-- ---------------------------------------------------------------- M
do
  local list = getWorld():getMetaGrid():getBuildings()
  local total, big, alarmed_big, alarmed_small = 0, 0, 0, 0
  local decay_hist, decays = {}, {}
  for i = 0, list:size() - 1 do
    local def = list:get(i)
    total = total + 1
    local rooms = def:getRooms():size()
    local al = def:isAlarmed()
    if rooms > 2 then
      big = big + 1
      if al then
        alarmed_big = alarmed_big + 1
        local d = num(fieldOf(def, "alarmDecay"))
        decays[#decays + 1] = d
      end
    elseif al then
      alarmed_small = alarmed_small + 1
    end
    if i % 500 == 0 then breathe() end
  end
  table.sort(decays)
  local sum = 0
  for _, d in ipairs(decays) do sum = sum + d end
  ctx.emit({kind = "alarms", buildings = total, big = big, alarmed_big = alarmed_big, alarmed_small = alarmed_small, decay_n = #decays,
            decay_min = decays[1], decay_max = decays[#decays], decay_mean = (#decays > 0) and sum / #decays or nil,
            decay_q = {decays[math.max(1, math.floor(#decays * 0.25))], decays[math.max(1, math.floor(#decays * 0.5))], decays[math.max(1, math.floor(#decays * 0.75))]}})
  -- the decay days of every alarmed building (to test the draw range and the shape)
  ctx.emit({kind = "alarm_decays", values = table.concat(decays, ",")})
end

do
  local cell = getCell()
  local bx, by = math.floor(bot:getX()), math.floor(bot:getY())
  local doors, locked_doors, windows, locked_windows, keyed = 0, 0, 0, 0, 0
  local seen = {}
  local R = 90
  for x = bx - R, bx + R do
    for y = by - R, by + R do
      local sq = cell:getGridSquare(x, y, 0)
      if sq then
        local objs = sq:getObjects()
        for i = 0, objs:size() - 1 do
          local o = objs:get(i)
          if instanceof(o, "IsoDoor") then
            doors = doors + 1
            if o:isLocked() then locked_doors = locked_doors + 1 end
            if try_call(function() return o:isLockedByKey() end) == true then keyed = keyed + 1 end
          elseif instanceof(o, "IsoWindow") then
            windows = windows + 1
            if o:isLocked() then locked_windows = locked_windows + 1 end
          end
        end
      end
    end
    if x % 10 == 0 then breathe() end
  end
  ctx.emit({kind = "locked", doors = doors, locked_doors = locked_doors, keyed_doors = keyed, windows = windows, locked_windows = locked_windows})
end

-- ---------------------------------------------------------------- spawn helpers (zombies are kept until a batch ends)
local function spawn_one(fake)
  local x, y = math.floor(bot:getX()) + 6, math.floor(bot:getY())
  local list = addZombiesInOutfit(x, y, 0, 1, "Generic01", 0, false, false, fake or false, false, false, false, 1.0)
  return list and list:get(0)
end
local function remove_all(zs) for _, z in ipairs(zs) do pcall(function() z:removeFromWorld(); z:removeFromSquare() end) end end

-- ---------------------------------------------------------------- C (fresh objects first: cognition 3, 2, then 4 and 1)
for _, cfg in ipairs({{3, 0}, {2, 0}, {4, 50}, {1, 0}}) do
  opt("ZombieLore.Cognition", cfg[1]); opt("ZombieLore.DoorOpeningPercentage", cfg[2])
  local c, zs = {}, {}
  for i = 1, 100 do
    local z = spawn_one()
    if z then zs[#zs + 1] = z; tally(c, tostring(num(fieldOf(z, "cognition")))) end
    breathe()
  end
  ctx.emit({kind = "cognition2", option = cfg[1], door_pct = cfg[2], n = #zs, counts = c})
  remove_all(zs)
end
opt("ZombieLore.Cognition", 3); opt("ZombieLore.DoorOpeningPercentage", 0)

for _, v in ipairs({2, 3, 4, 2, 3}) do
  opt("ZombieLore.CrawlUnderVehicle", v)
  local c, zs = {}, {}
  for i = 1, 250 do
    local z = spawn_one()
    if z then zs[#zs + 1] = z; tally(c, tostring(fieldOf(z, "canCrawlUnderVehicle"))) end
    breathe()
  end
  ctx.emit({kind = "crawlveh2", option = v, n = #zs, counts = c})
  remove_all(zs)
end
opt("ZombieLore.CrawlUnderVehicle", 5)

-- ---------------------------------------------------------------- A attached weapons
local function attached_count(z)
  local ok, n = pcall(function() return z:getAttachedItems():size() end)
  if ok then return n end
  return -1
end
local function attach_batch(tag, n)
  local c, zs = {}, {}
  for i = 1, n do
    local z = spawn_one()
    if z then zs[#zs + 1] = z; tally(c, tostring(attached_count(z))) end
    breathe()
  end
  ctx.emit({kind = "attached", tag = tag, n = #zs, counts = c,
            chance = optget("ZombieLore.ChanceOfAttachedWeapon"), remove_zombie_loot = optget("RemoveZombieLoot"), weapon_loot = optget("WeaponLootNew"), ranged_loot = optget("RangedWeaponLootNew")})
  remove_all(zs)
end
attach_batch("start value 40", 500)
opt("ZombieLore.ChanceOfAttachedWeapon", 100)
attach_batch("runtime value 100 (cached?)", 200)
opt("ZombieLore.ChanceOfAttachedWeapon", 40)
opt("RemoveZombieLoot", true); opt("WeaponLootNew", 0); opt("RangedWeaponLootNew", 0)
attach_batch("remove zombie loot, melee and ranged weapon loot 0", 200)
opt("WeaponLootNew", 0.6); opt("RangedWeaponLootNew", 0)
attach_batch("remove zombie loot, ranged loot 0 only", 200)
opt("RemoveZombieLoot", false); opt("WeaponLootNew", 0); opt("RangedWeaponLootNew", 1.2)
attach_batch("keep zombie loot, weapon loot 0", 200)
opt("WeaponLootNew", 0.6)
