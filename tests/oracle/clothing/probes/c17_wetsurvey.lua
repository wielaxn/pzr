-- c17: wetting and drying of every clothing item alone: item wetness gained in one update of rain 1 with the water resistance set to 0 and with its own, and
-- lost in one update at 15 degrees from wetness 100 (own value), with the weight and the covered-part count
local _ok, _err = pcall(function()
local cm = getClimateManager()
local precip, temperature = cm:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY), cm:getClimateFloat(ClimateManager.FLOAT_TEMPERATURE)
local function force(rain, temp)
  cm:resetOverrides(); cm:resetAdmin()
  precip:setEnableAdmin(true); precip:setAdminValue(rain)
  temperature:setEnableAdmin(true); temperature:setAdminValue(temp)
  gt:setTimeOfDay(12.0 + ((ctx.ticks() * 7) % 600) / 60.0); gt:update(false); cm:update()
end
local sq = OUT[4]
local p = newp(0, 0, sq)
local all = getScriptManager():getAllItems()
local list = {}
for i = 0, all:size() - 1 do
  local sc = all:get(i)
  if tostring(sc:getItemType()) == "base:clothing" then list[#list + 1] = sc:getFullName() end
end
local function gain(full, wres)
  p:clearWornItems()
  local it = wear(p, full)
  if wres then it:setWaterResistance(wres) end
  it:setWetness(0)
  set_m(4.5); p:update()
  return it:getWetness(), it
end
force(1.0, 15)
local rain = {}
for _, f in ipairs(list) do
  pcall(function()
    local g0, it = gain(f, 0)
    local g1 = gain(f, nil)
    rain[f] = {g0, g1, it:getNbrOfCoveredParts(), it:getWaterResistance()}
  end)
end
force(0, 15)
for _, f in ipairs(list) do
  pcall(function()
    p:clearWornItems()
    local it = wear(p, f)
    local wr = it:getWaterResistance()
    it:setWetness(100)
    set_m(4.5); p:update()
    local r = rain[f]
    ctx.emit({kind = "wetitem", full = f, g0 = r and r[1], gown = r and r[2], cov = r and r[3], wres = wr, dry = 100 - it:getWetness(), ins = it:getInsulation(), wind = it:getWindresistance(), loc = tostring(it:getBodyLocation())})
  end)
end
cm:resetOverrides(); cm:resetAdmin()
ctx.emit({kind = "done"})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c17", err = tostring(_err)}) end
