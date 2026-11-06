-- wp4: appliance rates against game time (the clock moved by ten minutes per update, so the world's ten-minute events and hourly steps run): stove and microwave heating and cooling,
-- barbecue fuel, battery radio drain with the grid on and off, stove with a generator and no grid.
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
-- advance the clock by `hours` game hours in ten-minute steps, one update each; calls f(step) after every step
local function advance(hours, f)
  for s = 1, hours * 6 do
    local t = gt:getTimeOfDay() + 1 / 6
    if t >= 24 then t = t - 24 end
    gt:setTimeOfDay(t)
    ctx.tick(1)
    if f then f(s) end
  end
end

section("R1_stove_heat", function()
  gridon()
  local st = find("Stove", 12)
  local picks = {}
  for _, e in ipairs(st) do
    local c = tostring(e.o:getContainer() and e.o:getContainer():getType() or "none")
    if (c == "stove" or c == "microwave") and not picks[c] then picks[c] = e end
  end
  for c, e in pairs(picks) do
    local o = e.o
    pcall(function() o:Toggle() end)
    local ser = {}
    advance(3, function(s) if s % 3 == 0 then ser[#ser + 1] = string.format("%.1f", q(o, "getCurrentTemperature") == "ERR" and -1 or q(o, "getCurrentTemperature")) end end)
    local row = {kind = "r1", cont = c, on = q(o, "Activated"), heat_every_half_hour = table.concat(ser, " "), cons = q(o, "getGeneratorPowerConsumption")}
    pcall(function() o:Toggle() end)
    local ser2 = {}
    advance(3, function(s) if s % 3 == 0 then ser2[#ser2 + 1] = string.format("%.1f", q(o, "getCurrentTemperature") == "ERR" and -1 or q(o, "getCurrentTemperature")) end end)
    row.cool_every_half_hour = table.concat(ser2, " ")
    ctx.emit(row)
  end
end)

section("R2_barbecue", function()
  gridon()
  local list = find("Barbecue", 4)
  for idx, e in ipairs(list) do
    local o = e.o
    pcall(function() o:setFuelAmount(100) end)
    pcall(function() o:setLit(true) end)
    ctx.tick(2)
    local ser = {}
    local lit_until = -1
    advance(4, function(s)
      if s % 2 == 0 then ser[#ser + 1] = string.format("%s/%s", tostring(q(o, "getFuelAmount")), tostring(q(o, "isLit") and 1 or 0)) end
      if q(o, "isLit") == true then lit_until = s end
    end)
    ctx.emit({kind = "r2", idx = idx, spr = tostring(o:getSprite():getName()), fuel_every_20min = table.concat(ser, " "), lit_until_step = lit_until})
  end
end)

section("R3_radio", function()
  for idx, e in ipairs(find("Radio", 2)) do
    local o = e.o
    local dd = o:getDeviceData()
    for _, mode in ipairs({"grid_on", "grid_off"}) do
      if mode == "grid_on" then gridon() else gridoff() end
      pcall(function() dd:setPower(1.0) end)
      pcall(function() dd:setIsTurnedOn(true) end)
      ctx.tick(2)
      local ser = {}
      advance(2, function(s) if s % 6 == 0 then ser[#ser + 1] = string.format("%.5f", q(dd, "getPower") == "ERR" and -1 or q(dd, "getPower")) end end)
      ctx.emit({kind = "r3", idx = idx, mode = mode, use_delta = q(dd, "getUseDelta"), on = q(dd, "getIsTurnedOn"), power_hourly = table.concat(ser, " ")})
      pcall(function() dd:setIsTurnedOn(false) end)
    end
  end
  gridon()
end)

section("R4_stove_generator", function()
  gridoff()
  local st = find("Stove", 12)
  local e
  for _, x in ipairs(st) do if tostring(x.o:getContainer() and x.o:getContainer():getType() or "") == "stove" then e = x; break end end
  if not e then return end
  local o, sq = e.o, e.sq
  local G
  for r = 1, 12 do
    for dx = -r, r do for dy = -r, r do
      if not G and math.max(math.abs(dx), math.abs(dy)) == r then
        local s = cell:getGridSquare(sq:getX() + dx, sq:getY() + dy, 0)
        if s and s:isFree(false) and s:isOutside() and s:getObjects():size() <= 1 then G = s end
      end
    end end
  end
  if not G then return end
  local gen = IsoGenerator.new(instanceItem("Base.Generator"), cell, G)
  gen:setCondition(100); gen:setFuel(10); gen:setConnected(true); gen:setActivated(true)
  ctx.tick(15)
  local row = {kind = "r4", elec = sq:haveElectricity(), use0 = gen:getTotalPowerUsing(), act0 = q(o, "Activated")}
  pcall(function() o:Toggle() end)
  ctx.tick(3)
  row.act1 = q(o, "Activated")
  gen:setActivated(false); ctx.tick(3); gen:setActivated(true); ctx.tick(12)
  row.use1 = gen:getTotalPowerUsing()
  gen:setActivated(false); ctx.tick(5)
  row.act_gen_off = q(o, "Activated"); row.elec_gen_off = sq:haveElectricity()
  pcall(function() o:Toggle() end)
  ctx.emit(row)
  pcall(function() gen:remove() end)
  pcall(function() G:transmitRemoveItemFromSquare(gen) end)
  gridon()
end)
