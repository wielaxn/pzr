-- e4: second pass on power: the random draw of the shut day, plumbing, typed appliance objects against a generator, noise per window, batteries
local indoor, outdoor = INN[1], OUT[1]
-- the random draw of the shut day: the call wants one argument
for _, form in ipairs({"enum", "zero", "self"}) do
  for e = 1, 9 do
    opt("ElecShut", e); opt("WaterShut", e)
    local ev, wv = {}, {}
    local ok1, er1, ok2, er2
    for i = 1, 30 do
      ok1, er1 = pcall(function() if form == "enum" then so:randomElectricityShut(e) elseif form == "zero" then so:randomElectricityShut(0) else so:randomElectricityShut(so) end end)
      ok2, er2 = pcall(function() if form == "enum" then so:randomWaterShut(e) elseif form == "zero" then so:randomWaterShut(0) else so:randomWaterShut(so) end end)
      ev[#ev + 1] = optget("ElecShutModifier"); wv[#wv + 1] = optget("WaterShutModifier")
    end
    ctx.emit({kind = "draw2", form = form, enum = e, elec = table.concat(ev, ","), water = table.concat(wv, ","), ok = tostring(ok1) .. ":" .. tostring(er1) .. " " .. tostring(ok2) .. ":" .. tostring(er2)})
    if form ~= "enum" then break end
  end
end
opt("ElecShut", 2); opt("WaterShut", 2); opt("ElecShutModifier", 14); opt("WaterShutModifier", 14)
-- plumbing objects within the loaded area
local pipes, seenNames = {}, {}
for dx = -60, 60 do for dy = -60, 60 do
  local sq = cell:getGridSquare(px + dx, py + dy, 0)
  if sq then
    local objs = sq:getObjects()
    for i = 0, objs:size() - 1 do
      local o = objs:get(i)
      local ok, isp = pcall(function() return o:getSprite() and o:getSprite():getProperties():Is(IsoFlagType.waterPiped) end)
      if ok and isp and #pipes < 8 then pipes[#pipes + 1] = o end
    end
  end
end end
ctx.emit({kind = "pipes", n = #pipes})
opt("WaterShutModifier", 5)
for _, age in ipairs({0, 100, 119.9, 120.1, 130, 1000}) do
  setclock(age + 0.001); ctx.tick(2)
  for i, o in ipairs(pipes) do
    local row = {kind = "pipe", i = i, t = age, name = tostring(o:getObjectName()), sprite = tostring(o:getSprite():getName())}
    pcall(function() row.haswater = o:hasWater() end)
    pcall(function() row.amount = o:getWaterAmount() end)
    pcall(function() row.max = o:getWaterMax() end)
    pcall(function() row.tainted = o:isTaintedWater() end)
    pcall(function() row.source = tostring(o:isWaterSource()) end)
    pcall(function() row.piped = tostring(o:hasExternalWaterSource()) end)
    ctx.emit(row)
  end
end
opt("WaterShutModifier", 14)
-- generator, grid off
setclock(2000); opt("ElecShutModifier", 5); ctx.tick(2)
local G = outdoor
for _, sq in ipairs(OUT) do
  local ok = true
  for _, c in ipairs({{-21, -21}, {21, 21}, {-21, 21}, {21, -21}}) do if not cell:getGridSquare(sq:getX() + c[1], sq:getY() + c[2], 0) then ok = false end end
  if ok then G = sq; break end
end
local gen
try("gen new", function()
  gen = IsoGenerator.new(instanceItem("Base.Generator"), cell, G)
  gen:setCondition(100); gen:setFuel(10); gen:setConnected(true); gen:setActivated(true)
  return "use=" .. gen:getTotalPowerUsing()
end)
ctx.tick(15)
local function use() return gen:getTotalPowerUsing() end
local function recount() gen:setActivated(false); ctx.tick(3); gen:setActivated(true); ctx.tick(12) end
if gen then
  local gx, gy = G:getX(), G:getY()
  ctx.emit({kind = "gen_at2", x = gx, y = gy, use = use(), items = tostring(gen:getItemsPowered():size())})
  -- is the baseline the world's own appliances? count them: objects with a consumption in range
  local owned = {}
  for dx = -20, 20 do for dy = -20, 20 do
    local sq = cell:getGridSquare(gx + dx, gy + dy, 0)
    if sq and dx * dx + dy * dy <= 400 then
      local objs = sq:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        local ok, c = pcall(function() return o:getGeneratorPowerConsumption() end)
        if ok and c and c > 0 then owned[#owned + 1] = tostring(o:getObjectName()) .. ":" .. tostring(o:getSprite():getName()) .. "=" .. c end
      end
    end
  end end
  ctx.emit({kind = "owned", n = #owned, list = table.concat(owned, " ")})
  -- the range options: tile range and vertical range, read when the generator is switched on
  local function reach_counts(tag)
    local by = {}
    local far = {}
    for dz = -3, 4 do
      local pw, maxd2, minun = 0, -1, 1e9
      for dx = -37, 37 do for dy = -37, 37 do
        local sq = cell:getGridSquare(gx + dx, gy + dy, dz)
        if sq then
          local d2 = dx * dx + dy * dy
          if sq:haveElectricity() then pw = pw + 1; if d2 > maxd2 then maxd2 = d2 end else if d2 < minun then minun = d2 end end
        end
      end end
      by[#by + 1] = dz .. ":" .. pw .. "/" .. maxd2 .. "/" .. (minun == 1e9 and -1 or minun)
    end
    ctx.emit({kind = "range", tag = tag, levels = table.concat(by, " "), min = gen:getMinAffectedLevel(), max = gen:getMaxAffectedLevel()})
  end
  for _, tr in ipairs({5, 10, 20, 35}) do
    opt("GeneratorTileRange", tr); recount(); reach_counts("tile" .. tr)
  end
  opt("GeneratorTileRange", 20)
  for _, vr in ipairs({0, 1, 2, 3, 5}) do
    opt("GeneratorVerticalPowerRange", vr); recount(); reach_counts("vert" .. vr)
  end
  opt("GeneratorVerticalPowerRange", 3); recount()
  -- typed objects: which constructors exist and what class they give
  local spots = {}
  for dx = -8, 8 do for dy = -8, 8 do
    local sq = cell:getGridSquare(gx + dx, gy + dy, 0)
    if sq and sq:isFree(false) and sq:getObjects():size() <= 1 and (dx ~= 0 or dy ~= 0) and #spots < 60 then spots[#spots + 1] = sq end
  end end
  local typed = {
    {"stove", "IsoStove", "appliances_cooking_01_0"}, {"microwave", "IsoStove", "appliances_cooking_01_24"}, {"woodstove", "IsoFireplace", "appliances_cooking_01_16"},
    {"fireplace", "IsoFireplace", "crafted_01_26"}, {"brazier", "IsoFireplace", "crafted_02_42"}, {"campfire", "IsoFireplace", "camping_03_16"},
    {"tv", "IsoTelevision", "appliances_television_01_0"}, {"radio", "IsoRadio", "appliances_com_01_0"}, {"dryer", "IsoClothingDryer", "appliances_laundry_01_12"},
    {"washer", "IsoClothingWasher", "appliances_laundry_01_0"}, {"combo", "IsoCombinationWasherDryer", "appliances_laundry_01_32"},
  }
  local objs = {}
  for i, e in ipairs(typed) do
    local sq = spots[i * 3]
    local o, errs = nil, {}
    if sq then
      for _, form in ipairs({"cell_sq_sprite", "sq_sprite", "cell_sq_spritename_room"}) do
        if not o then
          local ok, r = pcall(function()
            local C = _G[e[2]]
            if form == "cell_sq_sprite" then return C.new(cell, sq, e[3]) elseif form == "sq_sprite" then return C.new(sq, e[3]) else return C.new(cell, sq, e[3], 0) end
          end)
          if ok and r then o = r else errs[#errs + 1] = form .. ":" .. tostring(r) end
        end
      end
      if o then pcall(function() sq:AddSpecialObject(o) end) end
    end
    objs[#objs + 1] = {name = e[1], o = o, sq = sq}
    local row = {kind = "typed", name = e[1], ctor = e[2], made = tostring(o ~= nil), cls = o and tostring(o:getObjectName()) or "", errs = table.concat(errs, " | "):sub(1, 300)}
    if o then pcall(function() row.con = o:getGeneratorPowerConsumption() end) end
    ctx.emit(row)
  end
  recount()
  ctx.emit({kind = "use_after_typed", use = use(), items = tostring(gen:getItemsPowered():size())})
  -- plain objects with containers (fridge, freezer): add, recount
  local fr = {}
  for i, spr in ipairs({"appliances_refrigeration_01_0", "appliances_refrigeration_01_16", "appliances_refrigeration_01_1"}) do
    local o = make(spr, spots[40 + i])
    fr[#fr + 1] = o
    recount()
    ctx.emit({kind = "fridge_added", i = i, sprite = spr, use = use(), items = tostring(gen:getItemsPowered():size())})
  end
  -- turn the typed things on one at a time and watch use
  for _, e in ipairs(objs) do
    if e.o then
      local before = use()
      pcall(function() e.o:setActivated(true) end)
      pcall(function() if e.o:getDeviceData() then e.o:getDeviceData():setIsTurnedOn(true) end end)
      pcall(function() e.o:setLit(true) end)
      recount()
      local row = {kind = "typed_on", name = e.name, before = before, after = use(), items = tostring(gen:getItemsPowered():size())}
      pcall(function() row.act = tostring(e.o:Activated()) end)
      pcall(function() row.lit = tostring(e.o:isLit()) end)
      pcall(function() row.con = e.o:getGeneratorPowerConsumption() end)
      pcall(function() row.temp = e.o:getCurrentTemperature() end)
      ctx.emit(row)
    end
  end
  -- fireplaces: fuel, temperature, heat reach
  local fps = {}
  for _, e in ipairs(objs) do
    if e.o and (e.name == "fireplace" or e.name == "brazier" or e.name == "woodstove" or e.name == "campfire") then
      local row = {kind = "fpapi2", name = e.name}
      for _, m in ipairs({"addFuel", "getFuelAmount", "getTemperature", "hasFuel", "isSmouldering", "extinguish", "useFuel", "setFuelAmount"}) do row[m] = type(e.o[m]) end
      ctx.emit(row)
      if type(e.o.addFuel) == "function" then fps[#fps + 1] = e end
    end
  end
  for _, e in ipairs(fps) do
    local row = {kind = "fp_fuel", name = e.name}
    pcall(function() row.fuel0 = e.o:getFuelAmount() end)
    pcall(function() e.o:addFuel(1) end)
    pcall(function() row.fuel1 = e.o:getFuelAmount() end)
    pcall(function() e.o:addFuel(100) end)
    pcall(function() row.fuel100 = e.o:getFuelAmount() end)
    pcall(function() e.o:setFuelAmount(2) end)
    pcall(function() row.fuel2 = e.o:getFuelAmount() end)
    pcall(function() e.o:setLit(true) end)
    pcall(function() row.lit = tostring(e.o:isLit()) end)
    ctx.emit(row)
  end
  gt:setMinutesPerDay(8)
  for step = 1, 10 do
    ctx.tick(60)
    for _, e in ipairs(fps) do
      local row = {kind = "fp_t", name = e.name, step = step, tod = gt:getTimeOfDay()}
      pcall(function() row.fuel = e.o:getFuelAmount() end)
      pcall(function() row.lit = tostring(e.o:isLit()) end)
      pcall(function() row.temp = e.o:getTemperature() end)
      pcall(function() row.smoulder = tostring(e.o:isSmouldering()) end)
      pcall(function() row.fire = tostring(e.sq:haveFire()) end)
      local heat = {}
      for d = 0, 8 do local ok, v = pcall(function() return cell:getHeatSourceTemperature(e.sq:getX() + d, e.sq:getY(), 0) end); heat[#heat + 1] = ok and string.format("%.2f", v) or "e" end
      row.heat = table.concat(heat, " ")
      ctx.emit(row)
    end
  end
  gt:setMinutesPerDay(90)
  for _, e in ipairs(fps) do pcall(function() e.o:extinguish() end) end
  -- the noise: count the sound events in a window of 100 updates running and 100 stopped
  local noises = {}
  pcall(function() Events.OnWorldSound.Add(function(x, y, z, radius, volume, src) noises[#noises + 1] = x .. "," .. y .. "," .. z .. "," .. radius .. "," .. volume end) end)
  local n0 = #noises; ctx.tick(100); local n1 = #noises
  gen:setActivated(false); ctx.tick(5); local n2 = #noises; ctx.tick(100); local n3 = #noises
  gen:setActivated(true); ctx.tick(5)
  ctx.emit({kind = "noise2", running = n1 - n0, stopped = n3 - n2, sample = noises[#noises] or ""})
  -- clean
  for _, e in ipairs(objs) do if e.o and e.sq then pcall(function() e.sq:RemoveTileObject(e.o) end) end end
  for _, o in ipairs(fr) do pcall(function() o:getSquare():RemoveTileObject(o) end) end
  pcall(function() gen:setActivated(false) end)
  pcall(function() gen:remove() end)
end
-- world light switches with a battery
do
  local sw = {}
  for dx = -60, 60 do for dy = -60, 60 do
    local sq = cell:getGridSquare(px + dx, py + dy, 0)
    if sq and #sw < 3 then
      local objs = sq:getObjects()
      for i = 0, objs:size() - 1 do if instanceof(objs:get(i), "IsoLightSwitch") and #sw < 3 then sw[#sw + 1] = objs:get(i) end end
    end
  end end
  ctx.emit({kind = "switches", n = #sw})
  setclock(3000); opt("ElecShutModifier", 5)
  for i, o in ipairs(sw) do
    pcall(function() o:setHasBattery(true) end)
    pcall(function() o:setUseBattery(true) end)
    pcall(function() o:setPower(1.0) end)
    pcall(function() o:setActivated(true) end)
  end
  ctx.tick(3)
  pcall(function() gt:setMinutesPerDay(1) end)
  local t0 = gt:getTimeOfDay()
  for k = 1, 8 do
    ctx.tick(30)
    for i, o in ipairs(sw) do
      local row = {kind = "swbat", i = i, k = k, tod = gt:getTimeOfDay()}
      pcall(function() row.power = o:getPower() end)
      pcall(function() row.act = tostring(o:isActivated()) end)
      pcall(function() row.can = tostring(o:canSwitchLight()) end)
      pcall(function() row.delta = o:getDelta() end)
      ctx.emit(row)
    end
  end
  pcall(function() gt:setMinutesPerDay(90) end)
  opt("ElecShutModifier", 14); setclock(10)
end
-- a portable radio and a flashlight: battery use by device update
do
  local rad = instanceItem("Base.Radio")
  local dd
  pcall(function() dd = rad:getDeviceData() end)
  ctx.emit({kind = "portable", radio = tostring(rad), dd = tostring(dd)})
  if dd then
    pcall(function() dd:setIsTurnedOn(true) end)
    pcall(function() dd:setPower(1.0) end)
    local row = {kind = "portable0"}
    for _, g in ipairs({"getPower", "getUseDelta", "getIsBatteryPowered", "getHasBattery", "getIsTurnedOn"}) do local ok, v = pcall(function() return dd[g](dd) end); row[g] = ok and (type(v) == "number" and v or tostring(v)) or "err" end
    ctx.emit(row)
    local ok, err = pcall(function() for k = 1, 600 do dd:updateSimple() end end)
    ctx.emit({kind = "portable1", ok = ok, err = tostring(err), power = dd:getPower(), on = tostring(dd:getIsTurnedOn())})
  end
  local torch = instanceItem("Base.HandTorch")
  local row = {kind = "torch0"}
  pcall(function() row.uses = torch:getCurrentUsesFloat(); row.delta = torch:getUseDelta(); row.act = tostring(torch:isActivated()) end)
  ctx.emit(row)
  pcall(function() torch:setActivated(true) end)
  for _, name in ipairs({"update", "updateAge", "Use", "UseAndSync"}) do ctx.emit({kind = "torchapi", name = name, t = type(torch[name])}) end
  pcall(function() for k = 1, 100 do torch:Use() end end)
  ctx.emit({kind = "torch1", uses = torch:getCurrentUsesFloat()})
end
