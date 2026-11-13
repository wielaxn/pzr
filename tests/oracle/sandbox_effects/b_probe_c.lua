-- b_probe_c: part B sandbox effects, run 3: the climate and day-night cycle options on a fast clock (one game day per minute).
-- For each setting the option is set, the clock runs for about 14 game hours and the precipitation, wind, temperature, snow and fog readings are sampled
-- every half second of wall time; the day-night values (dawn, dusk, daylight hours) are read after a midnight has passed.
-- Written for this project.

local function try_call(f) local ok, v = pcall(f) if ok then return v end return "n/a" end
local function tally(t, key) t[key] = (t[key] or 0) + 1 end
local mpd_normal = gt:getMinutesPerDay()

-- ---------------------------------------------------------------- D doors and windows made fresh (the locked draw is made when the object is made)
do
  local cell = getCell()
  local bx, by = math.floor(bot:getX()), math.floor(bot:getY())
  local door, window
  for x = bx - 90, bx + 90 do
    for y = by - 90, by + 90 do
      local sq = cell:getGridSquare(x, y, 0)
      if sq and not (door and window) then
        local objs = sq:getObjects()
        for i = 0, objs:size() - 1 do
          local o = objs:get(i)
          local nm = o:getSprite() and o:getSprite():getName() or ""
          if not door and instanceof(o, "IsoDoor") and not nm:find("fence") and not nm:find("garage") then door = {sq = sq, spr = o:getSprite(), north = o:getNorth(), name = nm} end
          if not window and instanceof(o, "IsoWindow") then window = {sq = sq, spr = o:getSprite(), north = o:getNorth(), name = nm} end
        end
      end
    end
  end
  ctx.emit({kind = "dw_found", door = door and door.name or "none", window = window and window.name or "none"})
  for v = 1, 6 do
    opt("LockedHouses", v)
    local dl, dk, dn, wl, wn = 0, 0, 0, 0, 0
    for i = 1, 300 do
      if door then
        local ok, d = pcall(function() return IsoDoor.new(cell, door.sq, door.spr, door.north) end)
        if ok and d then dn = dn + 1; if d:isLocked() then dl = dl + 1 end; if try_call(function() return d:isLockedByKey() end) == true then dk = dk + 1 end end
      end
      if window then
        local ok, w = pcall(function() return IsoWindow.new(cell, window.sq, window.spr, window.north) end)
        if ok and w then wn = wn + 1; if w:isLocked() then wl = wl + 1 end end
      end
      if i % 50 == 0 then breathe() end
    end
    ctx.emit({kind = "lockeddraw", option = v, doors = dn, locked_doors = dl, keyed_doors = dk, windows = wn, locked_windows = wl})
  end
  opt("LockedHouses", 6)
end

-- ---------------------------------------------------------------- A attached weapons with the loot settings re-read (the start value is 100 percent)
do
  local x, y = math.floor(bot:getX()) + 6, math.floor(bot:getY())
  local function batch(tag, n)
    local c, zs, kinds = {}, {}, {}
    for i = 1, n do
      local list = addZombiesInOutfit(x, y, 0, 1, "Generic01", 0, false, false, false, false, false, false, 1.0)
      local z = list and list:get(0)
      if z then
        zs[#zs + 1] = z
        local cnt = try_call(function() return z:getAttachedItems():size() end)
        tally(c, tostring(cnt))
        if cnt ~= "n/a" and cnt > 0 then
          local it = try_call(function() return z:getAttachedItems():get(0):getItem():getFullType() end)
          tally(kinds, tostring(it))
        end
      end
      breathe()
    end
    ctx.emit({kind = "attached2", tag = tag, n = #zs, counts = c, kinds = kinds, remove = optget("RemoveZombieLoot"), weapon = optget("WeaponLootNew"), ranged = optget("RangedWeaponLootNew")})
    for _, z in ipairs(zs) do pcall(function() z:removeFromWorld(); z:removeFromSquare() end) end
  end
  local function reread() ItemPicker.InitSandboxLootSettings() end
  batch("start (chance 100)", 150)
  opt("RemoveZombieLoot", true); reread()
  batch("remove zombie loot, defaults", 150)
  opt("WeaponLootNew", 0); reread()
  batch("remove zombie loot, melee loot 0", 150)
  opt("RangedWeaponLootNew", 0); reread()
  batch("remove zombie loot, melee and ranged loot 0", 150)
  opt("RemoveZombieLoot", false); reread()
  batch("keep zombie loot, melee and ranged loot 0", 150)
  opt("WeaponLootNew", 0.6); opt("RangedWeaponLootNew", 1.2); opt("RemoveZombieLoot", false); reread()
end


local function reading()
  local cm = getClimateManager()
  local function f(name) local ok, v = pcall(function() return cm[name](cm) end) if ok then return v end return nil end
  return {precip = f("getPrecipitationIntensity"), wind = f("getWindIntensity"), temp = f("getTemperature"), snowing = f("isSnowing"), raining = f("isRaining"),
          snowstr = f("getSnowStrength"), fog = f("getFogIntensity"), hour = gt:getTimeOfDay()}
end
local function summarize(samples, key)
  local lo, hi, sum, n = nil, nil, 0, 0
  for _, s in ipairs(samples) do
    local v = s[key]
    if type(v) == "number" then
      lo = (lo == nil or v < lo) and v or lo
      hi = (hi == nil or v > hi) and v or hi
      sum = sum + v; n = n + 1
    end
  end
  return {lo = lo, hi = hi, mean = n > 0 and sum / n or nil, n = n}
end
local function run_setting(tag, setter, seconds)
  setter()
  gt:setMinutesPerDay(1)
  local t0 = ctx.ms()
  local samples = {}
  local hour_start = gt:getTimeOfDay()
  while ctx.ms() - t0 < seconds * 1000 do
    ctx.tick(5)
    samples[#samples + 1] = reading()
  end
  gt:setMinutesPerDay(mpd_normal)
  local snowing = 0
  for _, s in ipairs(samples) do if s.snowing == true then snowing = snowing + 1 end end
  ctx.emit({kind = "cycle", tag = tag, n = #samples, hour_start = hour_start, hour_end = gt:getTimeOfDay(),
            precip = summarize(samples, "precip"), wind = summarize(samples, "wind"), temp = summarize(samples, "temp"), fog = summarize(samples, "fog"),
            snowstr = summarize(samples, "snowstr"), snowing_samples = snowing})
end
local function reset_weather() opt("ClimateCycle", 1); opt("FogCycle", 1); opt("DayNightCycle", 1) end

run_setting("natural", function() reset_weather() end, 30)
for _, v in ipairs({2, 3, 4, 5, 6}) do
  run_setting("ClimateCycle " .. v, function() reset_weather(); opt("ClimateCycle", v) end, 30)
end
for _, v in ipairs({2, 3}) do
  run_setting("FogCycle " .. v .. " (ClimateCycle 1)", function() reset_weather(); opt("FogCycle", v) end, 30)
end
run_setting("ClimateCycle 6 with FogCycle 2", function() reset_weather(); opt("ClimateCycle", 6); opt("FogCycle", 2) end, 30)
reset_weather()
run_setting("natural again", function() reset_weather() end, 15)

-- day-night cycle: the readings after a midnight has passed on the fast clock
for _, v in ipairs({2, 3, 1}) do
  opt("DayNightCycle", v)
  gt:setMinutesPerDay(1)
  local t0 = ctx.ms()
  while ctx.ms() - t0 < 75000 do ctx.tick(5) end
  gt:setMinutesPerDay(mpd_normal)
  local cm = getClimateManager()
  local out = {}
  local s = cm:getSeason()
  for _, fname in ipairs({"getDawn", "getDusk", "getDayHighNoon", "getDaylight"}) do
    local ok, val = pcall(function() return s[fname](s) end)
    out[fname] = ok and val or "n/a"
  end
  ctx.emit({kind = "daynight2", option = v, tod = gt:getTimeOfDay(), isDay = gt:isDay(), isNight = gt:isNight(), strength = cm:getDayLightStrength(), season = out})
end
opt("DayNightCycle", 1)
