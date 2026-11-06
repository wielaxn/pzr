-- boil2: what an oven does to the fluid in a pot inside it (sim.fluids.boil.001): control with the oven off, then on; amounts, fluids and oven numbers.
local found = findContainers({stove=true})
local st = found.stove
if not st then ctx.emit({kind="boil_none"}) else
  local function mkpot(label, fills)
    local pot = instanceItem("Base.Pot")
    local fc = pot:getFluidContainer()
    for _, f in ipairs(fills) do fc:addFluid(Fluid.Get(f[1]), f[2]) end
    st.cont:AddItem(pot)
    return {label=label, pot=pot, fc=fc, first=nil}
  end
  local pots = {
    mkpot("tainted_1.0", {{"TaintedWater", 1.0}}), mkpot("tainted_0.1", {{"TaintedWater", 0.1}}), mkpot("tainted_1.5", {{"TaintedWater", 1.5}}),
    mkpot("water_1.0", {{"Water", 1.0}}), mkpot("mixed_0.5_0.5", {{"Water", 0.5}, {"TaintedWater", 0.5}}), mkpot("beer_1.0", {{"Beer", 1.0}}),
    mkpot("bleach_0.5", {{"Bleach", 0.5}}), mkpot("milk_1.0", {{"CowMilk", 1.0}}), mkpot("petrol_0.5", {{"Petrol", 0.5}}),
  }
  local function snap(tag, k)
    local row = {kind="boil2", tag=tag, k=k, fl={}}
    for _, p in ipairs(pots) do
      local d = {}
      local ok, v = pcall(function() return p.fc:getAmount() end); d.amt = ok and v or "ERR"
      d.prim = tostring(p.fc:getPrimaryFluid()); d.tainted = p.fc:isTainted(); d.mix = p.fc:isMixture()
      d.tw = (pcall(function() return p.fc:getSpecificFluidAmount(Fluid.Get("TaintedWater")) end)) and p.fc:getSpecificFluidAmount(Fluid.Get("TaintedWater")) or -1
      row.fl[p.label] = d
    end
    ctx.emit(row)
  end
  st.obj:setMaxTemperature(200); st.obj:setActivated(false)
  snap("off_start", 0)
  ctx.tick(300); snap("off_300", 300)
  st.obj:setActivated(true)
  local seen = {}
  for k = 1, 600 do
    ctx.tick(1)
    for _, p in ipairs(pots) do
      local sig = tostring(p.fc:getPrimaryFluid()) .. "|" .. tostring(p.fc:isTainted()) .. "|" .. string.format("%.3f", p.fc:getAmount()) .. "|" .. tostring(p.fc:isMixture())
      if sig ~= seen[p.label] then ctx.emit({kind="boil2ev", label=p.label, k=k, sig=sig, cur=st.obj:getCurrentTemperature()}); seen[p.label] = sig end
    end
  end
  snap("on_600", 600)
  st.obj:setActivated(false)
  -- oven number 2
  st.obj:setMaxTemperature(100)
  local pot2 = mkpot("tainted_1.0_oven2", {{"TaintedWater", 1.0}})
  pots[#pots + 1] = pot2
  ctx.tick(200)
  st.obj:setActivated(true)
  local first
  for k = 1, 800 do
    ctx.tick(1)
    if not first and not pot2.fc:isTainted() then first = k end
  end
  ctx.emit({kind="boil2_oven2", purified_at=first, cur=st.obj:getCurrentTemperature()})
  st.obj:setActivated(false)
  for _, p in ipairs(pots) do st.cont:Remove(p.pot) end
end
ctx.emit({kind="boil2_done"})
