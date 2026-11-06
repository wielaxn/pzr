-- wp2: appliances of the loaded world, second pass: stove and microwave (switching, temperature, timer, grid off, generator), television and radio (device data, battery drain,
-- generator use), barbecue (fuel, lit, temperature), light switch with battery, campfire system names.
local function nm(o) local ok, v = pcall(function() return tostring(o:getObjectName()) end); return ok and v or "?" end
local function find(name, limit)
  local out = {}
  local R = 56
  for dz = 0, 2 do for dx = -R, R do for dy = -R, R do
    local sq = cell:getGridSquare(px + dx, py + dy, dz)
    if sq then
      local objs = sq:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        if nm(o) == name and #out < (limit or 3) then out[#out + 1] = {o = o, sq = sq} end
      end
    end
  end end end
  return out
end
local function q(o, m, ...)
  local args = {...}
  local ok, v = pcall(function() return o[m](o, unpack(args)) end)
  if not ok then return "ERR" end
  if type(v) == "number" or type(v) == "boolean" or type(v) == "string" then return v end
  return tostring(v):sub(1, 40)
end
local function gridon() opt("ElecShutModifier", 14); setclock(10); ctx.tick(3) end
local function gridoff() opt("ElecShutModifier", 5); setclock(2000); ctx.tick(3) end

section("Q0_names", function()
  local function keys(t, n)
    local r = {}
    if type(t) ~= "table" then return tostring(t) end
    for k, v in pairs(t) do r[#r + 1] = tostring(k) .. ":" .. type(v) end
    table.sort(r)
    return table.concat(r, " "):sub(1, n or 1500)
  end
  ctx.emit({kind = "q0", name = "SCampfireSystem", v = keys(SCampfireSystem)})
  ctx.emit({kind = "q0", name = "SCampfireSystem.instance", v = keys(SCampfireSystem and SCampfireSystem.instance)})
  ctx.emit({kind = "q0", name = "SCampfireSystemCommands", v = keys(SCampfireSystemCommands)})
  ctx.emit({kind = "q0", name = "SCampfireGlobalObject", v = keys(SCampfireGlobalObject)})
  local ms = SCampfireSystem and SCampfireSystem.instance and methods(SCampfireSystem.instance) or ""
  ctx.emit({kind = "q0", name = "instance_methods", v = ms:sub(1, 1500)})
  local dd
  local tv = find("Television", 1)[1]
  if tv then dd = tv.o:getDeviceData(); ctx.emit({kind = "q0", name = "devicedata_methods", v = methods(dd):sub(1, 2500)}) end
  local st = find("Stove", 3)
  if st[1] then ctx.emit({kind = "q0", name = "stove_getters", v = (function() local r = {} for m in string.gmatch(methods(st[1].o), "[^,]+") do if string.find(m, "^get") or string.find(m, "^is") then r[#r + 1] = m end end return table.concat(r, " "):sub(1, 2500) end)()}) end
end)

section("Q1_stove", function()
  local list = find("Stove", 12)
  for idx, e in ipairs(list) do
    local o, sq = e.o, e.sq
    local kind = tostring(q(o, "getContainer"))
    for _, mode in ipairs({"grid_on", "grid_off"}) do
      if mode == "grid_on" then gridon() else gridoff() end
      local row = {kind = "q1", idx = idx, mode = mode, spr = tostring(o:getSprite():getName()), cont = tostring(o:getContainer() and o:getContainer():getType() or "none"), max = q(o, "getMaxTemperature")}
      row.act0 = q(o, "Activated"); row.cons0 = q(o, "getGeneratorPowerConsumption"); row.type = q(o, "getActivatableType")
      pcall(function() o:Toggle() end)
      ctx.tick(2)
      row.act1 = q(o, "Activated"); row.cons1 = q(o, "getGeneratorPowerConsumption")
      local temps = {}
      for t = 1, 12 do ctx.tick(10); temps[#temps + 1] = string.format("%.1f", q(o, "getCurrentTemperature") == "ERR" and -1 or q(o, "getCurrentTemperature")) end
      row.temps = table.concat(temps, " ")
      row.timer = q(o, "getTimer"); row.lit = q(o, "isLit"); row.changing = q(o, "isTemperatureChanging")
      pcall(function() o:Toggle() end)
      ctx.tick(2)
      row.act2 = q(o, "Activated")
      local temps2 = {}
      for t = 1, 6 do ctx.tick(10); temps2[#temps2 + 1] = string.format("%.1f", q(o, "getCurrentTemperature") == "ERR" and -1 or q(o, "getCurrentTemperature")) end
      row.cool = table.concat(temps2, " ")
      ctx.emit(row)
      if idx >= 4 then break end
    end
    if idx >= 4 then break end
  end
  gridon()
end)

section("Q2_tv_radio", function()
  for _, cls in ipairs({"Television", "Radio"}) do
    for idx, e in ipairs(find(cls, 2)) do
      local o, sq = e.o, e.sq
      local dd = o:getDeviceData()
      local row = {kind = "q2", cls = cls, idx = idx, spr = tostring(o:getSprite():getName())}
      for _, m in ipairs({"getIsBatteryPowered", "getPower", "getIsTurnedOn", "getUseDelta", "getHasBattery", "getMinChannel", "getMaxChannel", "getDeviceChannel", "getDeviceVolume", "isTwoWay", "getTransmitRange", "getMicRange",
          "getIsHighTier", "getBatteryPower", "getBatteryUseRate", "getPowerDelta", "isPlayingMedia", "getMediaType", "getParent", "getDeviceName"}) do
        row[m] = q(dd, m)
      end
      row.cons = q(o, "getGeneratorPowerConsumption"); row.elec = sq:haveElectricity(); row.grid = sq:hasGridPower()
      -- battery drain: turn on with a full battery, 400 updates, the power each 100
      for _, mode in ipairs({"grid_on", "grid_off"}) do
        if mode == "grid_on" then gridon() else gridoff() end
        pcall(function() dd:setPower(1.0) end)
        pcall(function() dd:setIsTurnedOn(true) end)
        ctx.tick(2)
        local ser = {string.format("%.5f", q(dd, "getPower") == "ERR" and -1 or q(dd, "getPower"))}
        for t = 1, 4 do ctx.tick(50); ser[#ser + 1] = string.format("%.5f", q(dd, "getPower") == "ERR" and -1 or q(dd, "getPower")) end
        row["drain_" .. mode] = table.concat(ser, " ")
        row["on_" .. mode] = q(dd, "getIsTurnedOn"); row["cons_on_" .. mode] = q(o, "getGeneratorPowerConsumption")
        pcall(function() dd:setIsTurnedOn(false) end)
      end
      gridon()
      ctx.emit(row)
    end
  end
end)

section("Q3_barbecue", function()
  for idx, e in ipairs(find("Barbecue", 3)) do
    local o = e.o
    local row = {kind = "q3", idx = idx, spr = tostring(o:getSprite():getName()), fuel0 = q(o, "getFuelAmount"), lit0 = q(o, "isLit"), temp0 = q(o, "getTemperature")}
    pcall(function() o:setFuelAmount(100) end)
    row.fuel1 = q(o, "getFuelAmount"); row.hasFuel = q(o, "hasFuel")
    pcall(function() o:setLit(true) end)
    ctx.tick(2)
    row.lit1 = q(o, "isLit")
    local ser = {}
    for t = 1, 10 do ctx.tick(30); ser[#ser + 1] = string.format("%s/%s", tostring(q(o, "getFuelAmount")), tostring(q(o, "getTemperature"))) end
    row.ser = table.concat(ser, " ")
    -- an hour of game time at the fast day
    local fuel_before = q(o, "getFuelAmount")
    for h = 1, 4 do
      local t = gt:getTimeOfDay() + 1
      if t >= 24 then t = t - 24 end
      gt:setTimeOfDay(t); ctx.tick(30)
    end
    row.fuel_after_4_hours = q(o, "getFuelAmount"); row.fuel_before_hours = fuel_before; row.lit_after = q(o, "isLit")
    pcall(function() o:extinguish() end)
    ctx.tick(2)
    row.lit_after_extinguish = q(o, "isLit")
    ctx.emit(row)
  end
end)

section("Q4_switch_battery", function()
  for idx, e in ipairs(find("LightSwitch", 3)) do
    local o = e.o
    local row = {kind = "q4", idx = idx, spr = tostring(o:getSprite():getName()), hasBatt = q(o, "getHasBattery"), power = q(o, "getPower"), useBatt = q(o, "getUseBattery"), act = q(o, "isActivated")}
    gridoff()
    pcall(function() o:setHasBattery(true) end); pcall(function() o:setPower(1.0) end); pcall(function() o:setUseBattery(true) end)
    pcall(function() o:setActivated(true) end)
    ctx.tick(2)
    row.can = q(o, "canSwitchLight"); row.act_on = q(o, "isActivated")
    local ser = {}
    for h = 1, 8 do
      local t = gt:getTimeOfDay() + 1
      if t >= 24 then t = t - 24 end
      gt:setTimeOfDay(t); ctx.tick(30)
      ser[#ser + 1] = string.format("%.5f", q(o, "getPower") == "ERR" and -1 or q(o, "getPower"))
    end
    row.hours = table.concat(ser, " ")
    gridon()
    ctx.emit(row)
  end
end)
