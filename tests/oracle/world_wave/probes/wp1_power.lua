-- wp1: power and appliances taken from the loaded world. P1 the power consumption of every kind of object in the loaded area (the table a generator sums); P2 for stoves, televisions,
-- radios, washers, dryers, fridges, fireplaces, barbecues: state, methods, switching with the grid on, with the grid off, with a generator in range, the generator's use with it on and off;
-- P3 the ElecShut draw; P4 generator range options read at creation.
local function nm(o)
  local ok, v = pcall(function() return tostring(o:getObjectName()) end)
  return ok and v or "?"
end
local function spr(o)
  local ok, v = pcall(function() return tostring(o:getSprite():getName()) end)
  return ok and v or "?"
end

section("P1_consumption_table", function()
  local classes, byspr = {}, {}
  local R = 56
  for dz = 0, 2 do
    for dx = -R, R do for dy = -R, R do
      local sq = cell:getGridSquare(px + dx, py + dy, dz)
      if sq then
        local objs = sq:getObjects()
        for i = 0, objs:size() - 1 do
          local o = objs:get(i)
          local okc, c = pcall(function() return o:getGeneratorPowerConsumption() end)
          local n = nm(o)
          local key = n
          local cl = classes[key]
          if not cl then cl = {n = 0, cons = {}, sprites = {}, samples = {}}; classes[key] = cl end
          cl.n = cl.n + 1
          if okc and c then cl.cons[tostring(c)] = (cl.cons[tostring(c)] or 0) + 1 end
          local s = spr(o)
          if #cl.samples < 3 then cl.samples[#cl.samples + 1] = (px + dx) .. "," .. (py + dy) .. "," .. dz .. ":" .. s end
          if okc and c and c > 0 then byspr[s] = {n = (byspr[s] and byspr[s].n or 0) + 1, c = c, cls = n} end
        end
      end
    end end
  end
  local names = {}
  for k in pairs(classes) do names[#names + 1] = k end
  table.sort(names)
  for _, k in ipairs(names) do
    local cl = classes[k]
    local cons = {}
    for c, n in pairs(cl.cons) do cons[#cons + 1] = c .. "x" .. n end
    ctx.emit({kind = "p1_class", name = k, n = cl.n, cons = table.concat(cons, ","), samples = table.concat(cl.samples, " ")})
  end
  for s, r in pairs(byspr) do ctx.emit({kind = "p1_powered_sprite", sprite = s, n = r.n, cons = r.c, cls = r.cls}) end
end)

-- find objects by class name (the name the object reports) in the loaded area
local function findobjs(wanted, limit)
  local out = {}
  local R = 56
  for dz = 0, 2 do for dx = -R, R do for dy = -R, R do
    local sq = cell:getGridSquare(px + dx, py + dy, dz)
    if sq then
      local objs = sq:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        local n = nm(o)
        if wanted[n] then
          out[n] = out[n] or {}
          if #out[n] < (limit or 3) then out[n][#out[n] + 1] = {o = o, sq = sq} end
        end
      end
    end
  end end end
  return out
end

section("P2_appliances", function()
  local wanted = {Stove = true, Television = true, Radio = true, ClothingWasher = true, ClothingDryer = true, CombinationWasherDryer = true, Fireplace = true, Barbecue = true,
    Microwave = true, Fridge = true, Freezer = true, WoodStove = true, Jukebox = true, Mannequin = true, RainBarrel = true, Waterbarrel = true, Lamp = true, LightSwitch = true,
    ["Wave signal"] = true, IsoWaveSignal = true, Campfire = true, ["Rain Barrel"] = true, IsoRadio = true, IsoTelevision = true, IsoStove = true}
  local found = findobjs(wanted, 3)
  local cnt = {}
  for k, v in pairs(found) do cnt[#cnt + 1] = k .. "=" .. #v end
  table.sort(cnt)
  ctx.emit({kind = "p2_found", v = table.concat(cnt, " ")})
  local so_ = getSandboxOptions()
  local done = {}
  for cls, list in pairs(found) do
    for idx, e in ipairs(list) do
      local o, sq = e.o, e.sq
      if not done[cls] then ctx.emit({kind = "p2_methods", cls = cls, v = methods(o)}); done[cls] = true end
      local row = {kind = "p2_obj", cls = cls, idx = idx, sprite = spr(o), x = sq:getX(), y = sq:getY(), z = sq:getZ()}
      local function q(key, f) local ok, v = pcall(f); row[key] = ok and ((type(v) == "number" or type(v) == "boolean") and v or tostring(v)) or ("ERR") end
      q("cons", function() return o:getGeneratorPowerConsumption() end)
      q("activated", function() return o:isActivated() end)
      q("elec", function() return sq:haveElectricity() end)
      q("grid", function() return sq:hasGridPower() end)
      q("isPowered", function() return o:isPowered() end)
      q("hasPower", function() return o:hasPower() end)
      q("canBeActivated", function() return o:canBeActivated() end)
      q("temperature", function() return o:getTemperature() end)
      q("maxTemp", function() return o:getMaxTemperature() end)
      q("fuel", function() return o:getFuelAmount() end)
      q("container", function() return o:getContainer() ~= nil and o:getContainer():getType() or "none" end)
      q("devicedata", function() local dd = o:getDeviceData(); return dd ~= nil and ("batt=" .. tostring(dd:getIsBatteryPowered()) .. " power=" .. tostring(dd:getPower()) .. " on=" .. tostring(dd:getIsTurnedOn())) or "none" end)
      ctx.emit(row)
    end
  end
  -- grid on: can it be switched, does it report power; grid off; generator
  local function try_switch(o, sq, tag)
    local res = {kind = "p2_switch", tag = tag, cls = nm(o), sprite = spr(o), x = sq:getX(), y = sq:getY()}
    local function snap(k) local ok, v = pcall(function() return o:isActivated() end); res[k] = ok and tostring(v) or "ERR" end
    snap("before")
    for _, f in ipairs({"Toggle", "toggle", "ToggleDoor"}) do end
    local ok1, e1 = pcall(function() o:setActivated(true) end); res.setOn = ok1 and "ok" or tostring(e1):sub(1, 60)
    ctx.tick(2); snap("after_setActivated_true")
    pcall(function() o:setActivated(false) end); ctx.tick(2); snap("after_setActivated_false")
    local ok2, e2 = pcall(function() o:Toggle() end); res.toggle = ok2 and "ok" or tostring(e2):sub(1, 60)
    ctx.tick(2); snap("after_Toggle")
    pcall(function() o:setActivated(false) end); ctx.tick(1)
    pcall(function() local dd = o:getDeviceData(); if dd then dd:setIsTurnedOn(true) end end); ctx.tick(2)
    res.device_on = (function() local ok, v = pcall(function() local dd = o:getDeviceData(); return dd and tostring(dd:getIsTurnedOn()) or "nodd" end) return ok and v or "ERR" end)()
    pcall(function() local dd = o:getDeviceData(); if dd then dd:setIsTurnedOn(false) end end)
    ctx.emit(res)
  end
  -- grid on (world age 10 h, modifier 14 days)
  opt("ElecShutModifier", 14); setclock(10); ctx.tick(3)
  for cls, list in pairs(found) do for idx, e in ipairs(list) do if idx <= 2 then try_switch(e.o, e.sq, "grid_on") end end end
  -- grid off
  opt("ElecShutModifier", 5); setclock(2000); ctx.tick(3)
  for cls, list in pairs(found) do for idx, e in ipairs(list) do if idx <= 2 then try_switch(e.o, e.sq, "grid_off") end end end
  -- generator in range of the first object of each class
  for cls, list in pairs(found) do
    local e = list[1]
    local ox, oy, oz = e.sq:getX(), e.sq:getY(), e.sq:getZ()
    local G
    for r = 1, 15 do
      for dx = -r, r do for dy = -r, r do
        if not G and math.max(math.abs(dx), math.abs(dy)) == r then
          local s = cell:getGridSquare(ox + dx, oy + dy, 0)
          if s and s:isFree(false) and s:isOutside() and s:getObjects():size() <= 1 then G = s end
        end
      end end
    end
    if G then
      local gen
      local okg, eg = pcall(function()
        gen = IsoGenerator.new(instanceItem("Base.Generator"), cell, G)
        gen:setCondition(100); gen:setFuel(10); gen:setConnected(true); gen:setActivated(true)
      end)
      if gen then
        ctx.tick(15)
        local function use() return gen:getTotalPowerUsing() end
        local row = {kind = "p2_gen", cls = cls, sprite = spr(e.o), dist2 = (G:getX() - ox) ^ 2 + (G:getY() - oy) ^ 2, elec = e.sq:haveElectricity(), use_off = use()}
        pcall(function() e.o:setActivated(true) end)
        pcall(function() local dd = e.o:getDeviceData(); if dd then dd:setIsTurnedOn(true) end end)
        gen:setActivated(false); ctx.tick(3); gen:setActivated(true); ctx.tick(12)
        row.use_on = use(); row.act = tostring((pcall(function() return e.o:isActivated() end)) and e.o:isActivated())
        pcall(function() e.o:setActivated(false) end)
        pcall(function() local dd = e.o:getDeviceData(); if dd then dd:setIsTurnedOn(false) end end)
        gen:setActivated(false); ctx.tick(3); gen:setActivated(true); ctx.tick(12)
        row.use_off2 = use()
        ctx.emit(row)
        pcall(function() gen:setActivated(false); gen:remove() end)
        pcall(function() G:transmitRemoveItemFromSquare(gen) end)
        ctx.tick(3)
      else
        ctx.emit({kind = "p2_gen", cls = cls, err = tostring(eg)})
      end
    end
  end
  opt("ElecShutModifier", 14); setclock(10)
end)

section("P3_draw", function()
  local so_ = getSandboxOptions()
  local ms = methods(so_)
  ctx.emit({kind = "p3_methods", v = ms})
  for e = 1, 9 do
    opt("ElecShut", e); opt("WaterShut", e)
    local vals, wvals = {}, {}
    for i = 1, 20 do
      opt("ElecShutModifier", -999); opt("WaterShutModifier", -999)
      pcall(function() so_:randomElectricityShut(e) end)
      pcall(function() so_:randomWaterShut(e) end)
      vals[#vals + 1] = optget("ElecShutModifier"); wvals[#wvals + 1] = optget("WaterShutModifier")
    end
    ctx.emit({kind = "p3_draw", enum = e, elec = table.concat(vals, ","), water = table.concat(wvals, ",")})
  end
  opt("ElecShut", 2); opt("WaterShut", 2); opt("ElecShutModifier", 14); opt("WaterShutModifier", 14)
end)
