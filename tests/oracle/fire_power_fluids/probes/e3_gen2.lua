-- e3: generator power use per appliance, condition, fuel per hour, noise, devices on and off the grid, a stove
if gen then
  local gx, gy = G:getX(), G:getY()
  local function use() return gen:getTotalPowerUsing() end
  ctx.emit({kind = "use_base", use = use()})
  -- appliances placed near the generator, one at a time (the world around may already hold powered ones: the baseline is the difference)
  local spots = {}
  for dx = -8, 8 do for dy = -8, 8 do
    local sq = cell:getGridSquare(gx + dx, gy + dy, 0)
    if sq and sq:isFree(false) and sq:getObjects():size() <= 1 and (dx ~= 0 or dy ~= 0) and #spots < 40 then spots[#spots + 1] = sq end
  end end
  local list = {{"fridge", "appliances_refrigeration_01_0"}, {"freezer", "appliances_refrigeration_01_16"}, {"stove", "appliances_cooking_01_0"}, {"microwave", "appliances_cooking_01_24"}, {"tv", "appliances_television_01_0"}, {"radio", "appliances_com_01_0"},
    {"dryer", "appliances_laundry_01_12"}, {"washer", "appliances_laundry_01_0"}, {"lamp", "lighting_indoor_01_0"}, {"fridge2", "appliances_refrigeration_01_1"}}
  local objs = {}
  for i, e in ipairs(list) do
    local sq = spots[i * 2]
    if sq then
      local before = use()
      local o, ok, err = make(e[2], sq)
      ctx.tick(12)
      local row = {kind = "appl", name = e[1], sprite = e[2], class = o and tostring(o:getObjectName()) or "nil", before = before, after = use(), items = tostring(gen:getItemsPowered() and gen:getItemsPowered():size() or "nil")}
      pcall(function() row.havepower = sq:haveElectricity() end)
      if o then pcall(function() row.conpower = tostring(o:getGeneratorPowerConsumption()) end) end
      ctx.emit(row)
      objs[#objs + 1] = {o = o, sq = sq, name = e[1]}
    end
  end
  -- turn the stove and radio on, then read the use again
  for _, e in ipairs(objs) do
    if e.o and (e.name == "stove" or e.name == "microwave") then
      pcall(function() e.o:setActivated(true) end)
      ctx.tick(12)
      ctx.emit({kind = "appl_on", name = e.name, act = tostring(pcall(function() return e.o:Activated() end)), use = use()})
    end
    if e.o and (e.name == "tv" or e.name == "radio") then
      local dd
      pcall(function() dd = e.o:getDeviceData() end)
      if dd then pcall(function() dd:setIsTurnedOn(true) end) end
      ctx.tick(12)
      ctx.emit({kind = "appl_on", name = e.name, dd = tostring(dd), on = dd and tostring(dd:getIsTurnedOn()) or "?", power = dd and dd:getPower() or -1, can = dd and tostring(dd:canBePoweredHere()) or "?", use = use()})
    end
  end
  -- condition
  for _, c in ipairs({100, 80, 50, 20, 5, 0}) do
    gen:setCondition(c); ctx.tick(12)
    ctx.emit({kind = "gen_cond", cond = c, read = gen:getCondition(), use = use(), act = gen:isActivated(), base = gen:getBasePowerConsumption()})
  end
  gen:setCondition(100); ctx.tick(5)
  -- fuel per game hour, by consumption option; the clock runs fast (minutes per day 1 if the build allows it)
  local mpdOk = pcall(function() gt:setMinutesPerDay(1) end)
  ctx.emit({kind = "mpd", ok = mpdOk, mpd = gt:getMinutesPerDay()})
  local noises = {}
  pcall(function() Events.OnWorldSound.Add(function(x, y, z, radius, volume, src) noises[#noises + 1] = x .. "," .. y .. "," .. z .. "," .. radius .. "," .. volume .. "," .. tostring(src) end) end)
  for _, copt in ipairs({0.1, 1, 0.5, 0}) do
    opt("GeneratorFuelConsumption", copt)
    gen:setFuel(10); gen:setActivated(true)
    ctx.tick(10)
    local f0, h0 = gen:getFuel(), gt:getTimeOfDay()
    local hours = {}
    for k = 1, 300 do
      ctx.tick(1)
      local f = gen:getFuel()
      if f ~= f0 then hours[#hours + 1] = string.format("%.4f@%.3f", f0 - f, gt:getTimeOfDay()); f0 = f end
      if #hours >= 4 then break end
    end
    ctx.emit({kind = "fuel", option = copt, base = gen:getBasePowerConsumption(), use = use(), drops = table.concat(hours, " "), tod0 = h0})
  end
  opt("GeneratorFuelConsumption", 0.1)
  ctx.emit({kind = "noise", n = #noises, first = noises[1] or "", last = noises[#noises] or ""})
  -- run out of fuel
  gen:setFuel(0.003); gen:setActivated(true)
  for k = 1, 200 do ctx.tick(1); if not gen:isActivated() then ctx.emit({kind = "empty", k = k, fuel = gen:getFuel()}); break end end
  ctx.emit({kind = "empty_end", act = gen:isActivated(), fuel = gen:getFuel(), near = G:haveElectricity()})
  pcall(function() gt:setMinutesPerDay(90) end)
  pcall(function() gen:setActivated(false) end)
  for _, e in ipairs(objs) do if e.o then pcall(function() e.sq:RemoveTileObject(e.o) end) end end
  pcall(function() gen:remove() end)
end
-- stove with the grid on, off, and a generator: does it heat
do
  local sq = OUT[10]
  local st = sq and make("appliances_cooking_01_0", sq)
  if st then
    for _, case in ipairs({{"grid_on", 10, false}, {"grid_off", 3000, false}}) do
      setclock(case[2]); opt("ElecShutModifier", 5)
      pcall(function() st:setActivated(false) end)
      ctx.tick(2)
      pcall(function() st:setActivated(true) end)
      ctx.tick(60)
      local row = {kind = "stove", tag = case[1], act = "?", temp = -1}
      pcall(function() row.act = tostring(st:Activated()) end)
      pcall(function() row.temp = st:getCurrentTemperature() end)
      pcall(function() row.max = st:getMaxTemperature() end)
      pcall(function() row.havegrid = sq:hasGridPower() end)
      ctx.emit(row)
    end
  end
end
-- devices on the grid, off the grid, world light switches
do
  local tv = make("appliances_television_01_0", OUT[12])
  local dd
  if tv then pcall(function() dd = tv:getDeviceData() end) end
  for _, age in ipairs({10, 3000}) do
    setclock(age); opt("ElecShutModifier", 5); ctx.tick(3)
    if dd then
      pcall(function() dd:setIsTurnedOn(true) end)
      ctx.tick(3)
      ctx.emit({kind = "tv", age = age, can = tostring(pcall(function() return dd:canBePoweredHere() end)), canv = (function() local ok, v = pcall(function() return dd:canBePoweredHere() end) return ok and tostring(v) or "err" end)(), on = tostring(dd:getIsTurnedOn()), power = dd:getPower()})
    end
  end
  local sw = {}
  for dx = -45, 45 do for dy = -45, 45 do
    local sq = cell:getGridSquare(px + dx, py + dy, 0)
    if sq and #sw < 6 then
      local objs = sq:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        if instanceof(o, "IsoLightSwitch") and #sw < 6 then sw[#sw + 1] = o end
      end
    end
  end end
  for _, age in ipairs({10, 3000}) do
    setclock(age); opt("ElecShutModifier", 5); ctx.tick(3)
    for i, o in ipairs(sw) do
      local row = {kind = "lswitch", i = i, age = age}
      pcall(function() row.can = tostring(o:canSwitchLight()) end)
      pcall(function() row.act = tostring(o:isActivated()) end)
      pcall(function() row.battery = tostring(o:getUseBattery()) .. "/" .. tostring(o:getHasBattery()) .. "/" .. tostring(o:getPower()) end)
      ctx.emit(row)
    end
  end
  opt("ElecShutModifier", 14); setclock(10)
end
