-- w5: plumbed fixtures across the water shut-off day (their fluid container), and a world light switch with a generator near it, grid off
local sinks, switches = {}, {}
for dx = -60, 60 do for dy = -60, 60 do
  local sq = cell:getGridSquare(px + dx, py + dy, 0)
  if sq then
    local objs = sq:getObjects()
    for i = 0, objs:size() - 1 do
      local o = objs:get(i)
      local ok, n = pcall(function() return o:getSprite():getName() end)
      if ok and n and (string.find(n, "fixtures_sinks") or string.find(n, "fixtures_bathroom_01")) and #sinks < 8 then sinks[#sinks + 1] = o end
      if instanceof(o, "IsoLightSwitch") and #switches < 4 then switches[#switches + 1] = o end
    end
  end
end end
ctx.emit({kind = "w5_found", sinks = #sinks, switches = #switches})
local function fcof(o)
  local fc
  pcall(function() fc = o:getFluidContainer() end)
  if not fc then pcall(function() fc = o:getComponent(ComponentType.FluidContainer) end) end
  return fc
end
opt("WaterShutModifier", 5); opt("ElecShutModifier", 5)
for _, age in ipairs({10, 119.9, 120.1, 130, 1000}) do
  setclock(age + 0.001); ctx.tick(3)
  for i, o in ipairs(sinks) do
    local row = {kind = "sink", age = age, i = i, sprite = tostring(o:getSprite():getName())}
    pcall(function() row.haswater = o:hasWater() end)
    local fc = fcof(o)
    row.fc = tostring(fc ~= nil)
    if fc then
      pcall(function() row.amount = fc:getAmount() end)
      pcall(function() row.cap = fc:getCapacity() end)
      pcall(function() row.source = tostring(fc:isWaterSource()) end)
      pcall(function() row.tainted = tostring(fc:isTainted()) end)
      pcall(function() row.prim = tostring(fc:getPrimaryFluid()) end)
      pcall(function() row.empty = tostring(fc:isEmpty()) end)
    end
    pcall(function() row.ext = tostring(o:hasExternalWaterSource()) end)
    pcall(function() row.sqwater = tostring(o:getSquare():hasWater()) end)
    ctx.emit(row)
  end
end
-- light switch and generator
setclock(3000.001); ctx.tick(3)
local sw = switches[1]
if sw then
  local sq = sw:getSquare()
  local G
  for r = 3, 30 do
    for dx = -r, r do for dy = -r, r do
      if not G and math.max(math.abs(dx), math.abs(dy)) == r then
        local s = cell:getGridSquare(sq:getX() + dx, sq:getY() + dy, 0)
        if s and s:isFree(false) and s:isOutside() and not s:isInARoom() then G = s end
      end
    end end
    if G then break end
  end
  local function state(tag) ctx.emit({kind = "sw_gen", tag = tag, can = tostring(sw:canSwitchLight()), act = tostring(sw:isActivated()), elec = tostring(sq:haveElectricity()), grid = tostring(sq:hasGridPower())}) end
  state("grid_off")
  if G then
    local d2 = (G:getX() - sq:getX()) ^ 2 + (G:getY() - sq:getY()) ^ 2
    local gen = IsoGenerator.new(instanceItem("Base.Generator"), cell, G)
    gen:setCondition(100); gen:setFuel(10); gen:setConnected(true); gen:setActivated(true)
    ctx.tick(15)
    ctx.emit({kind = "sw_gen_pos", d2 = d2})
    state("generator_on")
    pcall(function() sw:setActivated(not sw:isActivated()) end)
    ctx.tick(3)
    state("toggled")
    gen:setActivated(false); ctx.tick(15)
    state("generator_off")
    pcall(function() gen:remove() end)
  end
end
opt("WaterShutModifier", 14); opt("ElecShutModifier", 14); setclock(10)
