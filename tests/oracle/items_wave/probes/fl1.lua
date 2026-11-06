-- fl1: the "filled with clean water" answer, rain collection by built entities (rain collectors, amphorae, wells), heated water.
local function section(name, fn)
  local ok, err = pcall(fn)
  ctx.emit({kind="section", name=name, ok=ok, err=ok and nil or tostring(err)})
end
local function val(f) local ok, v = pcall(f); if ok then return v end return "ERR:" .. tostring(v) end
local function readfc(tag, c)
  local row = {kind="clean", tag=tag, amt=val(function() return c:getAmount() end), cap=val(function() return c:getCapacity() end)}
  for _, m in ipairs({"isFilledWithCleanWater", "isWaterSource", "isWaterOnlySource", "isTainted", "isPoisonous", "isFull", "isEmpty", "isMixture", "isPerceivedFluidToPlayer", "isHiddenAmount"}) do
    if m == "isPerceivedFluidToPlayer" then row[m] = val(function() return c:isPerceivedFluidToPlayer() end) else row[m] = val(function() return c[m](c) end) end
    row[m] = tostring(row[m])
  end
  ctx.emit(row)
end
section("clean", function()
  for _, t in ipairs({"Base.WaterBottle", "Base.WaterBottleEmpty", "Base.BucketEmpty", "Base.Pot", "Base.PopBottle", "Base.CanteenWater", "Base.Mugl", "Base.WaterJug", "Base.Teacup", "Base.BucketForged"}) do
    local ok, it = pcall(instanceItem, t)
    if ok and it and it:getFluidContainer() then
      local fc = it:getFluidContainer()
      readfc(t .. ":new", fc)
      if fc:isEmpty() then fc:addFluid(Fluid.Get("Water"), fc:getCapacity()); readfc(t .. ":filled", fc) end
      fc:removeFluid(fc:getAmount() / 2); readfc(t .. ":half", fc)
    else ctx.emit({kind="clean_skip", t=t}) end
  end
  local function mk(cap) local c = FluidContainer.CreateContainer(); c:setCapacity(cap); return c end
  local c = mk(2); c:addFluid("Water", 2); readfc("free:water_full", c)
  c = mk(2); c:addFluid("Water", 1); readfc("free:water_half", c)
  c = mk(2); c:addFluid("Water", 1); c:addFluid("TaintedWater", 0.01); readfc("free:water_plus_tainted_hundredth", c)
  c = mk(2); c:addFluid("Water", 1); c:addFluid("Bleach", 0.01); readfc("free:water_plus_bleach", c)
  c = mk(2); c:addFluid("CarbonatedWater", 1); readfc("free:carbonated", c)
  c = mk(2); c:addFluid("TaintedWater", 1); readfc("free:tainted", c)
  c = mk(2); c:addFluid("Water", 1); c:addFluid("Beer", 0.5); readfc("free:water_beer", c)
  c = mk(2); readfc("free:empty", c)
  -- a sink or a tap filling a container: not reachable here
end)

-- rain collectors built from entity scripts on outdoor squares
local climate = getClimateManager()
local precip = climate:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY)
local function setrain(v) if v <= 0 then precip:setEnableAdmin(false) else precip:setEnableAdmin(true); precip:setAdminValue(v) end end
local spots = {}
for x = px - 14, px + 14 do for y = py - 14, py + 14 do
  local s = cell:getGridSquare(x, y, 0)
  if s and s:isFree(false) and s:isOutside() and not s:isInARoom() and #spots < 12 then
    local ok = true
    for _, q in ipairs(spots) do if math.abs(q:getX() - x) < 2 and math.abs(q:getY() - y) < 2 then ok = false end end
    if ok then spots[#spots + 1] = s end
  end
end end
local built = {}
section("build", function()
  local plan = {{"Base.RainCollector", "carpentry_02_54"}, {"Base.RainCollectorRound", "carpentry_02_122"}, {"Base.RainCollector_Tarp", "carpentry_02_120"},
                {"Base.RainCollectorRound_Tarp", "carpentry_02_124"}, {"Base.Amphora", "crafted_04_33"}, {"Base.AmphoraClosed", "crafted_04_32"}, {"Base.Well", "camping_01_16"}}
  for i, pr in ipairs(plan) do
    local sq = spots[i]
    local rec = {kind="built", entity=pr[1], sprite=pr[2]}
    if sq then
      local ok, err = pcall(function()
        local o = IsoObject.new(cell, sq, pr[2])
        sq:AddTileObject(o)
        local es = getScriptManager():getGameEntityScript(pr[1])
        rec.script = tostring(es)
        GameEntityFactory.CreateIsoObjectEntity(o, es, true)
        local fc = o:getFluidContainer()
        rec.has_fc = fc ~= nil
        rec.cap = fc and fc:getCapacity() or -1
        rec.rain = val(function() return fc:getRainCatcher() end)
        built[#built + 1] = {name=pr[1], o=o, fc=fc, sq=sq}
      end)
      rec.ok = ok; rec.err = ok and nil or tostring(err)
    end
    ctx.emit(rec)
  end
end)
setrain(1.0); ctx.tick(10)
for _, b in ipairs(built) do b.last = b.fc:getAmount() end
for k = 1, 100 do
  ctx.tick(1)
  for _, b in ipairs(built) do
    local a = b.fc:getAmount()
    if k <= 4 or k == 100 then ctx.emit({kind="builtrain", name=b.name, k=k, amt=a, gain=a - b.last, prim=tostring(b.fc:getPrimaryFluid())}) end
    b.last = a
  end
end
for _, v in ipairs({0.25, 0.5}) do
  setrain(v); ctx.tick(3)
  for _, b in ipairs(built) do b.a0 = b.fc:getAmount() end
  ctx.tick(100)
  for _, b in ipairs(built) do ctx.emit({kind="builtrain_sweep", name=b.name, rain=v, gain=b.fc:getAmount() - b.a0, seen=climate:getRainIntensity()}) end
end
setrain(0)

-- water in a pot in the oven: does it heat?
local found = {}
for x = px - 40, px + 40 do for y = py - 40, py + 40 do
  local sq = cell:getGridSquare(x, y, 0)
  if sq and not found.stove then
    local objs = sq:getObjects()
    for i = 0, objs:size() - 1 do
      local o = objs:get(i)
      for c = 0, o:getContainerCount() - 1 do
        local cont = o:getContainerByIndex(c)
        if cont:getType() == "stove" and not found.stove then found.stove = {cont=cont, obj=o} end
      end
    end
  end
end end
if found.stove then
  local st = found.stove
  local pot = instanceItem("Base.Pot"); local fc = pot:getFluidContainer(); fc:addFluid(Fluid.Get("TaintedWater"), 1.0)
  st.cont:AddItem(pot)
  st.obj:setMaxTemperature(200); st.obj:setActivated(true)
  local function snap(k)
    local r = {kind="boil", k=k, heat=val(function() return pot:getHeat() end), amt=fc:getAmount(), prim=tostring(fc:getPrimaryFluid()), tainted=tostring(fc:isTainted()), poisonous=tostring(fc:isPoisonous())}
    r.temp = val(function() return pot:getTemperature() end)
    r.fctemp = val(function() return fc:getTemperature() end)
    ctx.emit(r)
  end
  snap(0)
  for k = 1, 8 do ctx.tick(100); snap(k * 100) end
  ctx.tick(1200); snap(2000)
  st.obj:setActivated(false)
  st.cont:Remove(pot)
end
ctx.emit({kind="fl1_done"})
