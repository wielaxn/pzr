-- d2: barricades on doors and windows: planks, metal sheet, metal bars; health by the builder's skill; what each state blocks; damage by thumps
do
  local function setlevel(ch, perk, n) pcall(function() ch:setPerkLevelDebug(perk, n) end) end
  local function itemof(t) return instanceItem(t) end
  local function barinfo(b)
    if not b then return {has = false} end
    return {has = true, planks = g(b, "getNumPlanks"), hp = g(b, "getHealth"), mhp = g(b, "getMaxHealth"), metal = g(b, "isMetal"), bars = g(b, "isMetalBar"),
            vis = g(b, "isBlockVision"), light = g(b, "getLightTransmission"), canplank = g(b, "canAddPlank")}
  end
  local function flat(prefix, t, r) for k, v in pairs(t) do r[prefix .. k] = v end end
  -- 1. which square carries the barricade: on a door (north edge, square 3,3) with addOpposite true / false
  for _, opp in ipairs({false, true}) do
    local d = addDoor(3, 3, true)
    local ok, b = pcall(function() return IsoBarricade.AddBarricadeToObject(d, opp) end)
    local r = {kind = "bar_side", opp = opp, ok = ok}
    if ok and b then
      local sq = b:getSquare()
      r.sx = sq and (sq:getX() - OX) or -1; r.sy = sq and (sq:getY() - OY) or -1
      flat("b_", barinfo(b), r)
    else r.err = tostring(b) end
    r.same = g(d, "getBarricadeOnSameSquare") ~= nil
    r.sameText = tostring(g(d, "getBarricadeOnSameSquare"))
    r.oppText = tostring(g(d, "getBarricadeOnOppositeSquare"))
    emit(r)
    clearall()
  end
  -- 2. health by the number of planks and by the builder's Carpentry level (the plank item is new, in full condition)
  for _, lvl in ipairs({0, 1, 2, 3, 5, 7, 10}) do
    local ch = newchar(7, 7)
    setlevel(ch, Perks.Woodwork, lvl)
    local d = addDoor(3, 3, true)
    local b = IsoBarricade.AddBarricadeToObject(d, false)
    for k = 1, 5 do
      local pl = itemof("Base.Plank")
      local ok, e = pcall(function() b:addPlank(ch, pl) end)
      local r = {kind = "bar_plank", lvl = lvl, k = k, ok = ok, err = ok and "" or tostring(e)}
      flat("b_", barinfo(b), r)
      r.doorbar = g(d, "isBarricaded")
      emit(r)
    end
    clearall(); killchar(ch)
  end
  -- 3. plank condition: planks of condition 1, 3, 5, 10 (the item's full condition is read first)
  do
    local ch = newchar(7, 7)
    local d = addDoor(3, 3, true)
    local b = IsoBarricade.AddBarricadeToObject(d, false)
    local pl = itemof("Base.Plank")
    emit({kind = "plank_item", cond = g(pl, "getCondition"), maxcond = g(pl, "getConditionMax")})
    clearall()
    for _, seq in ipairs({{10, 10, 10, 10}, {1, 1, 1, 1}, {5, 5, 5, 5}, {1, 5, 10, 10}, {10, 1, 10, 1}}) do
      local d4 = addDoor(3, 3, true)
      local b4 = IsoBarricade.AddBarricadeToObject(d4, false)
      for k, c in ipairs(seq) do
        local p4 = itemof("Base.Plank"); pcall(function() p4:setCondition(c) end)
        pcall(function() b4:addPlank(ch, p4) end)
        local r = {kind = "bar_cond_seq", seq = table.concat(seq, ","), k = k, cond = c}
        flat("b_", barinfo(b4), r); emit(r)
      end
      clearall()
    end
    for _, c in ipairs({1, 5, 10}) do
      local d2 = addDoor(5, 3, true)
      local b2 = IsoBarricade.AddBarricadeToObject(d2, false)
      local p2 = itemof("Base.Plank"); pcall(function() p2:setCondition(c) end)
      pcall(function() b2:addPlank(ch, p2) end)
      local r = {kind = "bar_cond", cond = c}
      flat("b_", barinfo(b2), r)
      emit(r)
      clearall()
    end
    clearall(); killchar(ch)
  end
  -- 4. metal sheet and metal bars, by Metal Welding and Carpentry level
  for _, lv in ipairs({{0, 0}, {0, 2}, {0, 5}, {0, 10}, {5, 0}, {7, 1}, {10, 2}}) do
    local ch = newchar(7, 7)
    setlevel(ch, Perks.Woodwork, lv[1]); setlevel(ch, Perks.MetalWelding, lv[2])
    local d = addDoor(3, 3, true)
    local b = IsoBarricade.AddBarricadeToObject(d, false)
    local ok, e = pcall(function() b:addMetal(ch, itemof("Base.SheetMetal")) end)
    local r = {kind = "bar_metal", carp = lv[1], weld = lv[2], ok = ok, err = ok and "" or tostring(e)}
    flat("b_", barinfo(b), r); emit(r)
    clearall()
    local d3 = addDoor(3, 3, true)
    local b3 = IsoBarricade.AddBarricadeToObject(d3, false)
    local ok3, e3 = pcall(function() b3:addMetalBar(ch, itemof("Base.MetalBar")) end)
    local r3 = {kind = "bar_bars", carp = lv[1], weld = lv[2], ok = ok3, err = ok3 and "" or tostring(e3)}
    flat("b_", barinfo(b3), r3); emit(r3)
    clearall(); killchar(ch)
  end
  -- 5. mixing: planks then metal; metal then planks; bars then planks
  do
    local ch = newchar(7, 7)
    local combos = {{"plank", "metal"}, {"metal", "plank"}, {"bars", "plank"}, {"plank", "bars"}, {"metal", "bars"}, {"bars", "metal"}}
    for _, c in ipairs(combos) do
      local d = addDoor(3, 3, true)
      local b = IsoBarricade.AddBarricadeToObject(d, false)
      local function add(kind)
        if kind == "plank" then return pcall(function() b:addPlank(ch, itemof("Base.Plank")) end)
        elseif kind == "metal" then return pcall(function() b:addMetal(ch, itemof("Base.SheetMetal")) end)
        else return pcall(function() b:addMetalBar(ch, itemof("Base.MetalBar")) end) end
      end
      local ok1 = add(c[1]); local i1 = barinfo(b)
      local ok2, e2 = add(c[2]); local i2 = barinfo(b)
      local r = {kind = "bar_mix", first = c[1], second = c[2], ok1 = ok1, ok2 = ok2, err2 = ok2 and "" or tostring(e2)}
      flat("a_", i1, r); flat("b_", i2, r); emit(r)
      clearall()
    end
    killchar(ch)
  end
  -- 6. removing
  do
    local ch = newchar(7, 7)
    local d = addDoor(3, 3, true)
    local b = IsoBarricade.AddBarricadeToObject(d, false)
    for k = 1, 3 do b:addPlank(ch, itemof("Base.Plank")) end
    local r = {kind = "bar_remove"}
    local p1 = g(b, "removePlank", ch)
    r.removed_item = tostring(p1); flat("after1_", barinfo(b), r)
    b:removePlank(ch); b:removePlank(ch)
    flat("after3_", barinfo(b), r)
    r.door_bar = g(d, "isBarricaded"); r.same = tostring(g(d, "getBarricadeOnSameSquare"))
    emit(r)
    clearall(); killchar(ch)
  end
end
