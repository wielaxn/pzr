-- wp3: generator range options read when the generator is made: a new generator after each change of the option, reach along the east axis and the vertical limits.
local G0
for _, sq in ipairs(sites(2, 40, function(s) return s:isOutside() and not s:isInARoom() and s:isFree(false) and s:getObjects():size() <= 1 end, 100)) do
  local ok = true
  for _, c in ipairs({{-38, 0}, {38, 0}}) do if not cell:getGridSquare(sq:getX() + c[1], sq:getY() + c[2], 0) then ok = false end end
  if ok and not G0 then G0 = sq end
end
setclock(10); opt("ElecShutModifier", 5); setclock(2000); ctx.tick(3)
local function reach(gen, G, tag)
  local far, near = -1, 1e9
  for dx = 0, 38 do
    local sq = cell:getGridSquare(G:getX() + dx, G:getY(), 0)
    if sq then
      if sq:haveElectricity() then far = dx else if near == 1e9 then near = dx end end
    end
  end
  local lv = {}
  for dz = -3, 4 do
    local sq = cell:getGridSquare(G:getX() + 1, G:getY(), dz)
    if sq then lv[#lv + 1] = dz .. ":" .. tostring(sq:haveElectricity()) end
  end
  ctx.emit({kind = "p_range", tag = tag, far_powered = far, first_unpowered = near, levels = table.concat(lv, " "), min = gen:getMinAffectedLevel(), max = gen:getMaxAffectedLevel()})
end
if G0 then
  for _, tr in ipairs({5, 10, 20, 35, 20}) do
    opt("GeneratorTileRange", tr)
    ctx.tick(2)
    local gen = IsoGenerator.new(instanceItem("Base.Generator"), cell, G0)
    gen:setCondition(100); gen:setFuel(10); gen:setConnected(true); gen:setActivated(true)
    ctx.tick(15)
    reach(gen, G0, "tile" .. tr .. "_new_after_change")
    -- change the option again while it exists and switch it off and on
    opt("GeneratorTileRange", 12); ctx.tick(2)
    gen:setActivated(false); ctx.tick(3); gen:setActivated(true); ctx.tick(12)
    reach(gen, G0, "tile" .. tr .. "_existing_after_change_to_12")
    gen:setActivated(false); ctx.tick(3)
    pcall(function() gen:remove() end)
    pcall(function() G0:transmitRemoveItemFromSquare(gen) end)
    ctx.tick(3)
  end
  opt("GeneratorTileRange", 20)
  for _, vr in ipairs({0, 1, 2, 5}) do
    opt("GeneratorVerticalPowerRange", vr); ctx.tick(2)
    local gen = IsoGenerator.new(instanceItem("Base.Generator"), cell, G0)
    gen:setCondition(100); gen:setFuel(10); gen:setConnected(true); gen:setActivated(true)
    ctx.tick(15)
    reach(gen, G0, "vert" .. vr .. "_new")
    gen:setActivated(false); ctx.tick(3)
    pcall(function() gen:remove() end)
    pcall(function() G0:transmitRemoveItemFromSquare(gen) end)
    ctx.tick(3)
  end
  opt("GeneratorVerticalPowerRange", 3)
end
setclock(10); opt("ElecShutModifier", 14)
