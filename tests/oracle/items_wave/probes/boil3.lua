-- boil3: when does tainted water in a pot in the oven turn into water? (boil2 did not reproduce fl1)
local found = findContainers({stove=true})
local st = found.stove
if not st then ctx.emit({kind="boil_none"}) else
  local function trial(label, on_first, pots_spec, ticks, pre_warm)
    st.obj:setMaxTemperature(200)
    st.obj:setActivated(false)
    ctx.tick(200)                                -- let the oven cool
    local cooled = st.obj:getCurrentTemperature()
    if pre_warm then st.obj:setActivated(true); ctx.tick(pre_warm) end
    local pots = {}
    for i, spec in ipairs(pots_spec) do
      local pot = instanceItem("Base.Pot"); local fc = pot:getFluidContainer()
      for _, f in ipairs(spec) do fc:addFluid(Fluid.Get(f[1]), f[2]) end
      st.cont:AddItem(pot)
      pots[i] = {pot=pot, fc=fc, first=nil}
    end
    if on_first then st.obj:setActivated(true) end
    local row = {kind="boil3", label=label, cooled=cooled, changes={}}
    for k = 1, ticks do
      ctx.tick(1)
      for i, p in ipairs(pots) do
        local sig = tostring(p.fc:getPrimaryFluid()) .. "|" .. tostring(p.fc:isTainted())
        if sig ~= p.last then if p.last then row.changes[#row.changes + 1] = {i=i, k=k, sig=sig, cur=st.obj:getCurrentTemperature()} end p.last = sig end
      end
    end
    row.final = {}
    for i, p in ipairs(pots) do row.final[i] = tostring(p.fc:getPrimaryFluid()) .. "|" .. tostring(p.fc:isTainted()) .. "|" .. string.format("%.3f", p.fc:getAmount()) end
    row.cur = st.obj:getCurrentTemperature()
    ctx.emit(row)
    for _, p in ipairs(pots) do st.cont:Remove(p.pot) end
  end
  trial("A_off_single", false, {{{"TaintedWater", 1.0}}}, 300)
  trial("B_on_single", true, {{{"TaintedWater", 1.0}}}, 300)
  trial("B2_on_single_again", true, {{{"TaintedWater", 1.0}}}, 300)
  trial("C_on_small", true, {{{"TaintedWater", 0.1}}}, 300)
  trial("D_on_two", true, {{{"TaintedWater", 1.0}}, {{"Water", 1.0}}}, 300)
  trial("E_prewarmed", false, {{{"TaintedWater", 1.0}}}, 300, 500)
  trial("F_on_beer_and_tainted", true, {{{"Beer", 1.0}}, {{"TaintedWater", 1.0}}}, 300)
  st.obj:setActivated(false)
end
ctx.emit({kind="boil3_done"})
