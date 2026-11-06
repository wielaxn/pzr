-- e2: the grid shut-off day (hasGridPower), the water shut-off, generator reach by square, power use per appliance, fuel per hour, noise, devices.
local indoor, outdoor = INN[1], OUT[1]
local function gridrow(tag, extra)
  local row = {kind = "grid", tag = tag, age = gt:getWorldAgeHours(), nights = gt:getNightsSurvived(), tod = gt:getTimeOfDay(), grid = indoor:hasGridPower(), gridout = outdoor:hasGridPower(), nopow = indoor:isNoPower(), elec = indoor:haveElectricity()}
  for k, v in pairs(extra or {}) do row[k] = v end
  ctx.emit(row)
end
opt("ElecShutModifier", 5)
for _, age in ipairs({0, 1, 100, 119, 119.9, 119.99, 120, 120.01, 120.1, 121, 150}) do
  setclock(age); gridrow("m5_noticks", {t = age}); ctx.tick(2); gridrow("m5_ticks", {t = age})
end
for _, m in ipairs({0, 1, 2, 3, 14, 30, 100}) do
  opt("ElecShutModifier", m)
  for _, d in ipairs({-0.5, -0.02, 0, 0.02, 0.5}) do
    local age = m * 24 + d
    if age >= 0 then setclock(age); ctx.tick(1); gridrow("mod" .. m, {t = age}) end
  end
end
opt("ElecShutModifier", -1)
for _, age in ipairs({0, 100, 5000}) do setclock(age); ctx.tick(1); gridrow("mod-1", {t = age}) end
opt("ElecShutModifier", 14)
-- the random draws of the shut day
for e = 1, 9 do
  opt("ElecShut", e); opt("WaterShut", e)
  local ev, wv, oks = {}, {}, {}
  for i = 1, 40 do
    local ok1, e1 = pcall(function() so:randomElectricityShut() end)
    local ok2, e2 = pcall(function() so:randomWaterShut() end)
    ev[#ev + 1] = optget("ElecShutModifier"); wv[#wv + 1] = optget("WaterShutModifier")
    if i == 1 then oks = {tostring(ok1) .. ":" .. tostring(e1), tostring(ok2) .. ":" .. tostring(e2)} end
  end
  ctx.emit({kind = "draw", enum = e, elec = table.concat(ev, ","), water = table.concat(wv, ","), ok = table.concat(oks, " ")})
end
opt("ElecShut", 2); opt("WaterShut", 2); opt("ElecShutModifier", 14); opt("WaterShutModifier", 14)
-- water: pipes. Objects with a plumbing flag around the bot; their water readings across the shut day
local pipes = {}
for dx = -45, 45 do for dy = -45, 45 do
  local sq = cell:getGridSquare(px + dx, py + dy, 0)
  if sq and #pipes < 6 then
    local objs = sq:getObjects()
    for i = 0, objs:size() - 1 do
      local o = objs:get(i)
      local ok, isp = pcall(function() return o:getSprite() and o:getSprite():getProperties():Is(IsoFlagType.waterPiped) end)
      if ok and isp and #pipes < 6 then pipes[#pipes + 1] = o end
    end
  end
end end
ctx.emit({kind = "pipes", n = #pipes})
opt("WaterShutModifier", 5)
for _, age in ipairs({0, 100, 119.9, 120.1, 130, 1000}) do
  setclock(age); ctx.tick(2)
  for i, o in ipairs(pipes) do
    local row = {kind = "pipe", i = i, t = age, name = tostring(o:getObjectName()), sprite = tostring(o:getSprite():getName())}
    pcall(function() row.haswater = o:hasWater() end)
    pcall(function() row.amount = o:getWaterAmount() end)
    pcall(function() row.max = o:getWaterMax() end)
    pcall(function() row.tainted = o:isTaintedWater() end)
    pcall(function() row.source = tostring(o:isWaterSource()) end)
    ctx.emit(row)
  end
end
opt("WaterShutModifier", 14)
-- generator
setclock(2000); opt("ElecShutModifier", 5); ctx.tick(2)
local G = outdoor
for _, sq in ipairs(OUT) do   -- the first outdoor square with a 26 by 26 box of loaded squares around it
  local ok = true
  for _, c in ipairs({{-21, -21}, {21, 21}, {-21, 21}, {21, -21}}) do if not cell:getGridSquare(sq:getX() + c[1], sq:getY() + c[2], 0) then ok = false end end
  if ok then G = sq; break end
end
local gen
try("gen new", function()
  local item = instanceItem("Base.Generator")
  gen = IsoGenerator.new(item, cell, G)
  gen:setCondition(100); gen:setFuel(10); gen:setConnected(true); gen:setActivated(true)
  return "fuel=" .. gen:getFuel() .. " use=" .. gen:getTotalPowerUsing() .. " base=" .. gen:getBasePowerConsumption() .. " pct=" .. gen:getFuelPercentage()
end)
ctx.tick(15)
if gen then
  local gx, gy = G:getX(), G:getY()
  ctx.emit({kind = "gen_at", x = gx, y = gy, use = gen:getTotalPowerUsing(), base = gen:getBasePowerConsumption(), items = tostring(gen:getItemsPowered() and gen:getItemsPowered():size() or "nil")})
  for dz = -1, 5 do
    local pw, un = {}, {}
    for dx = -22, 22 do for dy = -22, 22 do
      local sq = cell:getGridSquare(gx + dx, gy + dy, dz)
      if sq then
        local s = dx .. "," .. dy
        if sq:haveElectricity() then pw[#pw + 1] = s else un[#un + 1] = s end
      end
    end end
    ctx.emit({kind = "reach_sq", dz = dz, powered = table.concat(pw, ";"), unpowered = table.concat(un, ";")})
  end
  -- connected and activated switches
  local probe = cell:getGridSquare(gx + 5, gy, 0)
  local function pwr(tag) ctx.emit({kind = "gen_flag", tag = tag, near = probe and probe:haveElectricity() or "nil", self = G:haveElectricity(), act = gen:isActivated(), conn = gen:isConnected(), use = gen:getTotalPowerUsing()}) end
  pwr("on")
  gen:setConnected(false); ctx.tick(15); pwr("unconnected")
  gen:setConnected(true); ctx.tick(15); pwr("connected_again")
  gen:setActivated(false); ctx.tick(15); pwr("off")
  gen:setActivated(true); ctx.tick(15); pwr("on_again")
end
