-- z0: how to get a zombie and a door toggle from a script on this server (variants tried, each reported)
do
  local sq = at(10, 10)
  local function try(label, fn)
    local ok, v = pcall(fn)
    emit({kind = "z0", label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
    return ok, v
  end
  local variants = {
    {"block_half_empty50", function() return addZombiesInOutfit(OX + 4.5, OY + 4.5, 0, 1, "", 50, false, false, false, false, false, false, 1.0) end},
    {"block_int_generic01", function() return addZombiesInOutfit(OX + 4, OY + 4, 0, 1, "Generic01", 0, false, false, false, false, false, false, 1.0) end},
    {"int_generic01", function() return addZombiesInOutfit(OX + 10, OY + 10, 0, 1, "Generic01", 0, false, false, false, false, false, false, 1.0) end},
    {"half_empty50", function() return addZombiesInOutfit(OX + 10.5, OY + 10.5, 0, 1, "", 50, false, false, false, false, false, false, 1.0) end},
    {"half_generic01", function() return addZombiesInOutfit(OX + 10.5, OY + 10.5, 0, 1, "Generic01", 50, false, false, false, false, false, false, 1.0) end},
    {"new", function() local z = IsoZombie.new(cell); z:setX(OX + 10.5); z:setY(OY + 10.5); z:setZ(0); return z end},
  }
  for _, v in ipairs(variants) do
    local ok, list = try(v[1], v[2])
    if ok and list then
      local n = -1
      pcall(function() n = list:size() end)
      emit({kind = "z0size", label = v[1], size = n})
      local z
      pcall(function() z = list:size() > 0 and list:get(0) or nil end)
      if z then emit({kind = "z0zombie", label = v[1], x = z:getX() - OX, y = z:getY() - OY, hp = g(z, "getHealth"), inworld = g(z, "isExistInTheWorld")}) pcall(function() killchar(z) end) end
    end
  end
  -- door toggles
  local ch = newchar(7, 7)
  local d = addDoor(3, 3, true)
  d:setLocked(false)
  for _, fn in ipairs({"ToggleDoor", "ToggleDoorActual", "ToggleDoorSilent"}) do
    local before = d:IsOpen()
    local ok, e = pcall(function() d[fn](d, ch) end)
    emit({kind = "z0toggle", fn = fn, ok = ok, err = ok and "" or tostring(e), before = before, after = d:IsOpen()})
    if d:IsOpen() ~= before then pcall(function() d:ToggleDoorSilent() end) end
  end
  ch:setX(OX + 3.5); ch:setY(OY + 3.5)
  emit({kind = "z0toggle_adjacent", before = d:IsOpen(), x = ch:getX() - OX, y = ch:getY() - OY})
  pcall(function() d:ToggleDoor(ch) end)
  emit({kind = "z0toggle_adjacent2", after = d:IsOpen()})
  killchar(ch)
  -- initial locks of doors: 300 made, locked before and after adding to the square
  local cnt = {before = 0, after = 0, lbk = 0, n = 0, open = 0}
  for i = 1, 300 do
    local s = at(1, 1)
    local dd = IsoDoor.new(cell, s, getSprite(DOORN), true)
    cnt.n = cnt.n + 1
    if dd:isLocked() then cnt.before = cnt.before + 1 end
    s:AddSpecialObject(dd)
    if dd:isLocked() then cnt.after = cnt.after + 1 end
    if dd:isLockedByKey() then cnt.lbk = cnt.lbk + 1 end
    if dd:IsOpen() then cnt.open = cnt.open + 1 end
    s:transmitRemoveItemFromSquare(dd)
  end
  cnt.kind = "initial_locks"
  emit(cnt)
  for _, name in ipairs({"fixtures_doors_01_1", "fixtures_doors_01_0", "fixtures_doors_02_1", "walls_garage_01_1", "walls_garage_01_0", "fixtures_doors_fences_01_1", "fixtures_doors_fences_01_0", "carpentry_01_49", "location_community_church_small_01_1", "fixtures_bathroom_01_1"}) do
    local c = {kind = "initial_locks_sprite", sprite = name, n = 0, locked = 0, lbk = 0, open = 0}
    local nf = getSprite(name) ~= nil
    c.sprite_ok = nf
    if nf then
      for i = 1, 200 do
        local s = at(1, 1)
        local dd = IsoDoor.new(cell, s, getSprite(name), true)
        c.n = c.n + 1
        s:AddSpecialObject(dd)
        if dd:isLocked() then c.locked = c.locked + 1 end
        if dd:isLockedByKey() then c.lbk = c.lbk + 1 end
        if dd:IsOpen() then c.open = c.open + 1 end
        s:transmitRemoveItemFromSquare(dd)
      end
    end
    emit(c)
  end
  clearall()
end
