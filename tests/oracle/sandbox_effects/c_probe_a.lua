-- c_probe_a: sandbox effects, part C, run 1 (joined after tests/oracle/world_wave/probes/wlib.lua; run with --data alib.lua=tests/oracle/animals/probes/alib.lua)
-- Sections: V0 SandboxVars table against the option objects, F1 farming yield by FarmingAmountNew, N1 rat index, G0 fire fuel maximum, A1 animals numbers,
-- A2 egg hatch, A3 mating season, F2 water by PlantResilience (with the Lua table synced), F3 inside plants by KillInsideCrops, C1 compost time,
-- P1 fuel pump, G1 exterior generators, V1..V4 vehicles.
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()

-- set an option on the object and write the objects into the Lua table the shipped Lua reads
local function optv(name, v)
  so:getOptionByName(name):setValue(v)
  so:toLua()
end
local function pc(f) local ok, v = pcall(f) if ok then return v end return "ERR:" .. tostring(v) end

section("V0_vars", function()
  local names = {"PlantResilience", "Rain", "Temperature", "FoodRotSpeed", "LockedCar", "CarGasConsumption"}
  for _, n in ipairs(names) do
    local o = so:getOptionByName(n)
    local d = o:getDefaultValue()
    local before = SandboxVars[n]
    o:setValue(1)
    local obj1 = o:getValue()
    local after_set = SandboxVars[n]
    so:toLua()
    local after_tolua = SandboxVars[n]
    o:setValue(d)
    so:toLua()
    ctx.emit({kind = "v0", name = n, default = d, vars_before = before, object_after_set = obj1, vars_after_set = after_set, vars_after_toLua = after_tolua, vars_restored = SandboxVars[n]})
  end
  ctx.emit({kind = "v0_map", map_allow_world = pc(function() return SandboxVars.Map.AllowWorldMap end), map_type = type(SandboxVars.Map)})
end)

section("F1_yield", function()
  local props = farming_vegetableconf.props.Carrots
  local function draw(health, bonus, amount, n)
    optv("FarmingAmountNew", amount)
    local sum, mn, mx = 0, 1e9, -1e9
    for i = 1, n do
      local plant = {health = health, bonusYield = bonus, cursed = false, aphidLvl = 0, slugsLvl = 0}
      local v = getVegetablesNumber(props.minVeg, props.maxVeg, props.minVegAutorized, props.maxVegAutorized, plant, 0)
      sum = sum + v; if v < mn then mn = v end; if v > mx then mx = v end
    end
    return sum / n, mn, mx
  end
  for _, health in ipairs({30, 60, 100}) do
    for _, amount in ipairs({0.1, 1, 2, 10}) do
      local mean, mn, mx = draw(health, false, amount, 400)
      ctx.emit({kind = "f1", health = health, amount = amount, n = 400, mean = mean, min = mn, max = mx, global_leak = tostring(numberOfVeg)})
    end
  end
  optv("FarmingAmountNew", 1)
  ctx.emit({kind = "f1_props", minVeg = props.minVeg, maxVeg = props.maxVeg, minA = props.minVegAutorized, maxA = props.maxVegAutorized})
end)

section("N1_rats", function()
  local base = gt:getWorldAgeHours()
  for _, mx in ipairs({0, 1, 10, 25, 50}) do
    for _, du in ipairs({0, 1, 90, 365}) do
      optv("MaximumRatIndex", mx); optv("DaysUntilMaximumRatIndex", du)
      for _, age in ipairs({0, 12, 24, 36, 240, 1080, 2160, 5000, 12000}) do
        setclock(age)
        ctx.emit({kind = "n1", max = mx, days_until = du, age_hours = age, world_age_days_since_begin = pc(function() return gt:getWorldAgeDaysSinceBegin() end), index = so:getCurrentRatIndex()})
      end
    end
  end
  optv("MaximumRatIndex", 25); optv("DaysUntilMaximumRatIndex", 90)
  setclock(10)
end)

section("G0_fuelmax", function()
  for _, h in ipairs({1, 8, 24, 168}) do
    so:getOptionByName("MaximumFireFuelHours"):setValue(h)
    ctx.emit({kind = "g0", hours = h, fuel_max = pc(function() return getCampingFuelMax() end)})
  end
  so:getOptionByName("MaximumFireFuelHours"):setValue(8)
end)

section("A1_animals", function()
  local cow = A.add(cell, "cow", px + 4, py + 40)
  local ewe = A.add(cell, "ewe", px + 6, py + 40)
  local sow = A.add(cell, "sow", px + 8, py + 40)
  local hen = A.add(cell, "hen", px + 10, py + 40)
  ctx.tick(3)
  for v = 1, 6 do
    optv("AnimalAgeModifier", v); optv("AnimalPregnancyTime", v); optv("AnimalMilkIncModifier", v); optv("AnimalWoolIncModifier", v)
    optv("AnimalStatsModifier", v); optv("AnimalMetaStatsModifier", v)
    local dc, de, ds = cow:getData(), ewe:getData(), sow:getData()
    ctx.emit({kind = "a1", value = v,
      age_grow = pc(function() return dc:getAgeGrowModifier() end),
      preg_cow = pc(function() return dc:getPregnantPeriod() end), preg_sow = pc(function() return ds:getPregnantPeriod() end),
      next_preg_cow = pc(function() return dc:getTimeBeforeNextPregnancy() end), next_preg_sow = pc(function() return ds:getTimeBeforeNextPregnancy() end),
      milk_inc = pc(function() return dc:getMilkInc() end), wool_inc = pc(function() return de:getWoolInc() end)})
  end
  for _, k in ipairs({"AnimalAgeModifier", "AnimalPregnancyTime", "AnimalMilkIncModifier", "AnimalWoolIncModifier", "AnimalStatsModifier", "AnimalMetaStatsModifier"}) do optv(k, 4) end
  for _, a in ipairs({cow, ewe, sow, hen}) do pcall(function() a:setHealth(0) end) end
  ctx.tick(3)
end)

section("A2_egg", function()
  for v = 1, 6 do
    optv("AnimalEggHatch", v)
    local f = instanceItem("Base.Apple")
    local r = {}
    for _, t in ipairs({10, 100, 1000}) do
      pcall(function() f:setTimeToHatch(t) end)
      r[#r + 1] = pc(function() return f:getTimeToHatch() end)
    end
    ctx.emit({kind = "a2", value = v, hatch_10_100_1000 = table.concat(r, " ")})
  end
  optv("AnimalEggHatch", 4)
end)

section("A3_mating", function()
  local ewe = A.add(cell, "ewe", px + 6, py + 44)
  local hen = A.add(cell, "hen", px + 8, py + 44)
  ctx.tick(3)
  for _, flag in ipairs({true, false}) do
    optv("AnimalMatingSeason", flag)
    for m = 0, 11 do
      gt:setMonth(m)
      ctx.emit({kind = "a3", option = flag, month = m, ewe_have = pc(function() return ewe:haveMatingSeason() end), ewe_in = pc(function() return ewe:isInMatingSeason() end),
        hen_in = pc(function() return hen:isInMatingSeason() end)})
    end
  end
  gt:setMonth(6)
  optv("AnimalMatingSeason", true)
  for _, a in ipairs({ewe, hen}) do pcall(function() a:setHealth(0) end) end
  ctx.tick(3)
end)

-- ---------------------------------------------------------------- farming with the tick clock
local sys = SFarmingSystem.instance
local Cmd = SFarmingSystemCommands
local function newPlantAt(sq, name, skill)
  local args = {x = sq:getX(), y = sq:getY(), z = 0, skill = skill or 0, typeOfSeed = name, uses = 10}
  pcall(function() Cmd.plow(bot, args) end)
  pcall(function() Cmd.seed(bot, args) end)
  return sys:getLuaObjectAt(sq:getX(), sq:getY(), 0)
end
local cm = getClimateManager()
local precip = cm:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY)
local function setrain(v)
  precip:setEnableAdmin(true); precip:setAdminValue(v)
  ctx.tick(10)
end
local function freeSquares(n, outside)
  local out = {}
  for dx = 3, 40 do for dy = 3, 40 do
    local s = cell:getGridSquare(px + dx, py + dy, 0)
    if s and #out < n and s:TreatAsSolidFloor() and s:getObjects():size() == 1 and s:isFree(false) then
      if outside and s:isOutside() and not s:isInARoom() then out[#out + 1] = s end
      if (not outside) and s:isInARoom() and not s:isOutside() then out[#out + 1] = s end
    end
  end end
  return out
end
local function snapw(tag, list)
  local rows = {}
  for i, e in ipairs(list) do
    local pl = e.pl
    rows[#rows + 1] = string.format("%s:%s:w%.1f:h%.2f:wd%s", e.crop, pl.state, pl.waterLvl, pl.health, tostring(pl.hasWeeds))
  end
  ctx.emit({kind = "f_snap", tag = tag, hours = sys.hoursElapsed, rows = table.concat(rows, " ")})
end
local function runclock(hours, list, tag, every)
  for s = 1, hours * 6 do
    local t = gt:getTimeOfDay() + 1 / 6
    if t >= 24 then t = t - 24 end
    gt:setTimeOfDay(t)
    ctx.tick(1)
    if s % (every * 6) == 0 then snapw(tag .. "_h" .. (s / 6), list) end
  end
end
local function sow(squares, crops, water)
  local list = {}
  for i, sq in ipairs(squares) do
    local name = crops[(i - 1) % #crops + 1]
    local pl = newPlantAt(sq, name, 0)
    if pl then
      pl.health = 50
      pl.waterLvl = water
      list[#list + 1] = {crop = name, pl = pl, sq = sq}
    end
  end
  return list
end

section("F2_resilience", function()
  optv("PlantGrowingSeasons", false)
  gt:setMonth(6)
  setrain(0)
  local list = sow(freeSquares(12, true), {"Carrots", "Tomato", "Kale"}, 100)
  ctx.emit({kind = "f2_n", n = #list})
  for r = 1, 5 do
    optv("PlantResilience", r)
    for _, e in ipairs(list) do e.pl.waterLvl = 100 end
    runclock(24, list, "res" .. r, 3)
  end
  optv("PlantResilience", 3)
  optv("PlantGrowingSeasons", true)
  precip:setEnableAdmin(false)
end)

section("F3_inside", function()
  optv("PlantGrowingSeasons", false)
  gt:setMonth(6)
  setrain(0)
  local list = sow(freeSquares(6, false), {"Carrots", "Tomato", "Kale"}, 100)
  ctx.emit({kind = "f3_n", n = #list})
  for _, kill in ipairs({true, false, true}) do
    optv("KillInsideCrops", kill)
    for _, e in ipairs(list) do e.pl.health = 50; e.pl.waterLvl = 100 end
    runclock(12, list, "kill" .. tostring(kill), 4)
  end
  optv("KillInsideCrops", true)
  optv("PlantGrowingSeasons", true)
  precip:setEnableAdmin(false)
end)

-- ---------------------------------------------------------------- compost: a rotten food is composted after the option's hours
section("C1_compost", function()
  local comp
  for dx = -60, 60 do for dy = -60, 60 do
    local s = cell:getGridSquare(px + dx, py + dy, 0)
    if s and not comp then
      local objs = s:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        if instanceof(o, "IsoCompost") then comp = o; break end
      end
    end
  end end
  ctx.emit({kind = "c1_found", found = comp ~= nil})
  if comp then
    local hoursOf = {168, 336, 504, 672, 1008, 1344, 1680, 2016}
    for v = 1, 8 do
      optv("CompostTime", v)
      comp:setCompost(0)
      local c = comp:getContainer()
      c:clear()
      local age = 100
      setclock(age); ctx.tick(3)
      local f = instanceItem("Base.Apple")
      pcall(function() f:setAge(f:getOffAgeMax() + 100) end)
      c:AddItem(f)
      ctx.tick(2)
      local rows = {}
      local h = hoursOf[v]
      for _, step in ipairs({h - 24, 12, 24}) do
        age = age + step
        setclock(age)
        ctx.tick(3)
        rows[#rows + 1] = string.format("age+%d:items%d:ctime%.1f:compost%.1f", step, c:getItems():size(), pc(function() return f:getCompostTime() end), comp:getCompost())
      end
      ctx.emit({kind = "c1", option = v, expect_hours = pc(function() return so:getCompostHours() end), rows = table.concat(rows, " | ")})
    end
    optv("CompostTime", 2)
    setclock(10)
  end
end)

-- ---------------------------------------------------------------- fuel pump: the first reading draws the amount
section("P1_pump", function()
  local pumps = {}
  for dx = -70, 70 do for dy = -70, 70 do
    local s = cell:getGridSquare(px + dx, py + dy, 0)
    if s and #pumps < 3 then
      local objs = s:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        local ok, has = pcall(function() return o:getSprite():getProperties():Is("fuelAmount") end)
        if ok and has then pumps[#pumps + 1] = o end
      end
    end
  end end
  ctx.emit({kind = "p1_found", n = #pumps})
  setclock(10)
  for pi, pump in ipairs(pumps) do
    local keys = pc(function() local t = {} for k, v in pairs(pump:getModData()) do t[#t + 1] = tostring(k) .. "=" .. tostring(v) end return table.concat(t, ",") end)
    ctx.emit({kind = "p1_pump", index = pi, x = pump:getSquare():getX(), y = pump:getSquare():getY(), sprite_max = pc(function() return pump:getSprite():getProperties():Val("fuelAmount") end), moddata = keys,
      grid = pc(function() return pump:hasGridPower() end), first_read = pc(function() return pump:getPipedFuelAmount() end)})
  end
  if #pumps > 0 then
    local pump = pumps[1]
    local cfgs = {
      {name = "default", inf = false, mn = 0, mx = 0.8, empty = 20},
      {name = "infinite", inf = true, mn = 0, mx = 0.8, empty = 20},
      {name = "min.5max.5", inf = false, mn = 0.5, mx = 0.5, empty = 0},
      {name = "min.9max.2", inf = false, mn = 0.9, mx = 0.2, empty = 0},
      {name = "empty100", inf = false, mn = 0, mx = 1, empty = 100},
      {name = "full", inf = false, mn = 1, mx = 1, empty = 0},
    }
    for _, c in ipairs(cfgs) do
      optv("FuelStationGasInfinite", c.inf); optv("FuelStationGasMin", c.mn); optv("FuelStationGasMax", c.mx); optv("FuelStationGasEmptyChance", c.empty)
      local vals = {}
      for i = 1, 60 do
        pump:getModData().fuelAmount = nil
        vals[#vals + 1] = pc(function() return pump:getPipedFuelAmount() end)
      end
      ctx.emit({kind = "p1", cfg = c.name, vals = table.concat(vals, " ")})
    end
    optv("FuelStationGasInfinite", false); optv("FuelStationGasMin", 0); optv("FuelStationGasMax", 0.8); optv("FuelStationGasEmptyChance", 20)
    -- grid off and no generator: the amount stays unset
    setclock(5000)
    pump:getModData().fuelAmount = nil
    ctx.emit({kind = "p1_gridoff", read = pc(function() return pump:getPipedFuelAmount() end), moddata_after = tostring(pump:getModData().fuelAmount)})
    setclock(10)
  end
end)

-- ---------------------------------------------------------------- exterior generator
section("G1_exterior", function()
  local G0
  for _, sq in ipairs(sites(2, 40, function(s) return s:isOutside() and not s:isInARoom() and s:isFree(false) and s:getObjects():size() <= 1 end, 100)) do
    if not G0 then G0 = sq end
  end
  if G0 then
    setclock(2000); so:getOptionByName("ElecShutModifier"):setValue(5)
    ctx.tick(3)
    local gen = IsoGenerator.new(instanceItem("Base.Generator"), cell, G0)
    gen:setCondition(100); gen:setFuel(10); gen:setConnected(true); gen:setActivated(true)
    ctx.tick(15)
    for _, flag in ipairs({true, false, true}) do
      optv("AllowExteriorGenerator", flag)
      gen:setActivated(false); ctx.tick(3); gen:setActivated(true); ctx.tick(10)
      local sq1 = cell:getGridSquare(G0:getX() + 2, G0:getY(), 0)
      ctx.emit({kind = "g1", allow_exterior = flag, outdoor_square_powered = sq1 and sq1:haveElectricity() or "nosq", own = G0:haveElectricity()})
    end
    gen:setActivated(false); ctx.tick(3)
    pcall(function() gen:remove() end)
    pcall(function() G0:transmitRemoveItemFromSquare(gen) end)
    ctx.tick(3)
    optv("AllowExteriorGenerator", true)
  end
  so:getOptionByName("ElecShutModifier"):setValue(14)
  setclock(10)
end)

-- ---------------------------------------------------------------- vehicles
local function vspawn(name, k0)
  for k = (k0 or 0), (k0 or 0) + 80 do
    local sq = cell:getGridSquare(px + 4 + 3 * (k % 10), py + 3 * math.floor(k / 10), 0)
    if sq then
      local veh = addVehicleDebug(name, IsoDirections.N, nil, sq)
      if veh and veh:getMass() > 0 then return veh, k end
      if veh then pcall(function() veh:permanentlyRemove() end) end
    end
  end
  return nil
end
local function vremove(veh) pcall(function() veh:permanentlyRemove() end) end
local function partsum(veh)
  local s = 0
  for i = 0, veh:getPartCount() - 1 do
    local p = veh:getPartByIndex(i)
    local c = p:getCondition()
    if c and c >= 0 then s = s + (100 - c) end
  end
  return s
end

section("V1_gas", function()
  local N = 60
  local function tank(veh)
    local p = veh:getPartById("GasTank")
    return p:getContainerContentAmount(), p:getContainerCapacity()
  end
  for _, cfg in ipairs({{ch = 3, ig = 1}, {ch = 3, ig = 2}, {ch = 3, ig = 3}, {ch = 3, ig = 4}, {ch = 3, ig = 5}, {ch = 3, ig = 6}, {ch = 1, ig = 3}, {ch = 2, ig = 3}}) do
    optv("ChanceHasGas", cfg.ch); optv("InitialGas", cfg.ig)
    local vals, cap, empty = {}, 0, 0
    for rep = 1, N do
      local veh = vspawn("Base.CarNormal", (rep % 8) * 10)
      if veh then
        local a, c = tank(veh)
        cap = c
        vals[#vals + 1] = string.format("%.1f", a)
        if a == 0 then empty = empty + 1 end
        vremove(veh)
      end
      if rep % 20 == 0 then ctx.tick(1) end
    end
    ctx.emit({kind = "v1_gas", chance_has_gas = cfg.ch, initial_gas = cfg.ig, n = #vals, capacity = cap, empty = empty, vals = table.concat(vals, " ")})
  end
  optv("ChanceHasGas", 2); optv("InitialGas", 2)
end)

section("V2_locked", function()
  local N = 60
  for lc = 1, 6 do
    optv("LockedCar", lc)
    local locked, n, good = 0, 0, 0
    for rep = 1, N do
      local veh = vspawn("Base.CarNormal", (rep % 8) * 10)
      if veh then
        n = n + 1
        local p = veh:getPartById("DoorFrontLeft")
        if p and p:getDoor():isLocked() then locked = locked + 1 end
        if veh:isGoodCar() then good = good + 1 end
        vremove(veh)
      end
      if rep % 20 == 0 then ctx.tick(1) end
    end
    ctx.emit({kind = "v2_locked", locked_car = lc, n = n, front_left_locked = locked, good_cars = good})
  end
  optv("LockedCar", 4)
  for _, easy in ipairs({true, false}) do
    optv("VehicleEasyUse", easy)
    local row = {}
    for rep = 1, 6 do
      local veh = vspawn("Base.CarNormal", (rep % 8) * 10)
      if veh then
        local a, c = veh:getPartById("GasTank"):getContainerContentAmount(), veh:getPartById("GasTank"):getContainerCapacity()
        row[#row + 1] = string.format("gas%.1f/%.1f:locked%s:keys%s:engine%d:loud%d", a, c, tostring(veh:getPartById("DoorFrontLeft"):getDoor():isLocked()), tostring(veh:isKeysInIgnition()),
          veh:getEngineQuality(), veh:getEngineLoudness())
        vremove(veh)
      end
    end
    ctx.emit({kind = "v2_easy", easy_use = easy, rows = table.concat(row, " | ")})
  end
  optv("VehicleEasyUse", false)
end)

section("V3_survivor_condition", function()
  local N = 60
  for sv = 1, 4 do
    optv("RecentlySurvivorVehicles", sv)
    local good, n = 0, 0
    for rep = 1, N do
      local veh = vspawn("Base.CarNormal", (rep % 8) * 10)
      if veh then n = n + 1; if veh:isGoodCar() then good = good + 1 end; vremove(veh) end
      if rep % 20 == 0 then ctx.tick(1) end
    end
    ctx.emit({kind = "v3_survivor", option = sv, n = n, good_cars = good})
  end
  optv("RecentlySurvivorVehicles", 2)
  for gc = 1, 5 do
    optv("CarGeneralCondition", gc)
    local sums, eng, n = 0, 0, 0
    for rep = 1, 40 do
      local veh = vspawn("Base.CarNormal", (rep % 8) * 10)
      if veh and not veh:isGoodCar() then n = n + 1; sums = sums + partsum(veh); eng = eng + veh:getPartById("Engine"):getCondition(); vremove(veh) elseif veh then vremove(veh) end
      if rep % 20 == 0 then ctx.tick(1) end
    end
    ctx.emit({kind = "v3_condition", option = gc, n = n, mean_total_damage = n > 0 and sums / n or -1, mean_engine_condition = n > 0 and eng / n or -1})
  end
  optv("CarGeneralCondition", 3)
  for _, z in ipairs({0, 1, 2.5}) do
    optv("ZombieAttractionMultiplier", z)
    local row = {}
    for rep = 1, 4 do
      local veh = vspawn("Base.CarNormal", (rep % 8) * 10)
      if veh then row[#row + 1] = tostring(veh:getEngineLoudness()); vremove(veh) end
    end
    ctx.emit({kind = "v3_loud", multiplier = z, loudness = table.concat(row, " ")})
  end
  optv("ZombieAttractionMultiplier", 1)
end)

section("V4_crash", function()
  for _, front in ipairs({true, false}) do
    for imp = 1, 5 do
      optv("CarDamageOnImpact", imp)
      local sums, n = 0, 0
      for rep = 1, 8 do
        local veh = vspawn("Base.CarNormal", (rep % 8) * 10)
        if veh then
          local before = partsum(veh)
          local ok = pcall(function() veh:crash(40, front) end)
          ctx.tick(1)
          local after = partsum(veh)
          if ok then n = n + 1; sums = sums + (after - before) end
          vremove(veh)
        end
      end
      ctx.emit({kind = "v4_crash", front = front, impact_option = imp, n = n, mean_part_damage_added = n > 0 and sums / n or -1})
    end
  end
  optv("CarDamageOnImpact", 3)
end)

ctx.emit({kind = "c_probe_a_done"})
