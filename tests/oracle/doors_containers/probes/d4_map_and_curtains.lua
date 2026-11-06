-- d4: doors and windows of the loaded map (state, health, barricades, curtains); locks of fresh windows; curtain states and sight; the floor container
do
  local cnt = {doors = 0, windows = 0, thump = 0, curtains = 0}
  for dx = -70, 70 do for dy = -70, 70 do
    local s = cell:getGridSquare(px + dx, py + dy, 0)
    if s then
      local objs = s:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        local nm = tostring(o:getObjectName())
        if instanceof(o, "IsoDoor") then
          cnt.doors = cnt.doors + 1
          if cnt.doors <= 400 then
            emit({kind = "mapdoor", x = s:getX(), y = s:getY(), sprite = tostring(o:getSprite():getName()), north = g(o, "getNorth"), open = g(o, "isOpen"), locked = g(o, "isLocked"), lbk = g(o, "isLockedByKey"),
                  hp = g(o, "getHealth"), mhp = g(o, "getMaxHealth"), bar = g(o, "isBarricaded"), curt = g(o, "HasCurtains") ~= nil and g(o, "HasCurtains") ~= false, garage = g(o, "isGarageDoor"), room = s:getRoom() ~= nil})
          end
        elseif instanceof(o, "IsoWindow") then
          cnt.windows = cnt.windows + 1
          if cnt.windows <= 400 then
            emit({kind = "mapwindow", x = s:getX(), y = s:getY(), sprite = tostring(o:getSprite():getName()), north = g(o, "getNorth"), open = g(o, "isOpen"), locked = g(o, "isLocked"), perma = g(o, "isPermaLocked"),
                  smashed = g(o, "isSmashed"), glass = g(o, "isGlassRemoved"), hp = g(o, "getHealth"), bar = g(o, "isBarricaded"), curt = g(o, "HasCurtains") ~= nil and g(o, "HasCurtains") ~= false, room = s:getRoom() ~= nil})
          end
        elseif instanceof(o, "IsoCurtain") then
          cnt.curtains = cnt.curtains + 1
          if cnt.curtains <= 100 then emit({kind = "mapcurtain", x = s:getX(), y = s:getY(), sprite = tostring(o:getSprite():getName()), open = g(o, "IsOpen"), north = g(o, "getNorth")}) end
        elseif instanceof(o, "IsoThumpable") then
          cnt.thump = cnt.thump + 1
        end
      end
    end
  end end
  cnt.kind = "map_counts"; emit(cnt)
end
do
  -- fresh windows: locks
  local c = {kind = "window_locks", n = 0, locked = 0, perma = 0, both = 0, hp50 = 0}
  for i = 1, 400 do
    local s = at(1, 1)
    local w = IsoWindow.new(cell, s, getSprite(WINN), true)
    s:AddSpecialObject(w)
    c.n = c.n + 1
    local l, p = w:isLocked(), w:isPermaLocked()
    if l then c.locked = c.locked + 1 end
    if p then c.perma = c.perma + 1 end
    if l and p then c.both = c.both + 1 end
    if w:getHealth() == 50 then c.hp50 = c.hp50 + 1 end
    s:transmitRemoveItemFromSquare(w)
  end
  emit(c)
end
do
  -- curtains: a sheet on a window, open and closed, and what it does to sight and passage (window closed and open)
  local ch = newchar(6, 7)
  local function edge(north, x, y)
    local a = at(x, y)
    local bx, by = x, y
    if north then by = y - 1 else bx = x - 1 end
    local b = at(bx, by)
    return {ab = g(a, "isBlockedTo", b), los_ab = los(x, y, bx, by, false), los_ba = los(bx, by, x, y, false)}
  end
  for _, north in ipairs({true, false}) do
    for _, winopen in ipairs({false, true}) do
      local w = addWindow(3, 3, north)
      w:setIsLocked(false)
      if winopen then w:ToggleWindow(ch) end
      local before = edge(north, 3, 3)
      w:addSheet(ch)
      local cur = w:HasCurtains()
      local r = {kind = "curtain", north = north, winopen = winopen, has = cur ~= nil and cur ~= false, before_los = before.los_ab, before_ab = before.ab}
      if cur then
        r.cur_open = g(cur, "IsOpen"); r.cur_sprite = tostring(cur:getSprite():getName())
        local e1 = edge(north, 3, 3); r.after_los_ab = e1.los_ab; r.after_los_ba = e1.los_ba; r.after_ab = e1.ab
        g(cur, "ToggleDoorSilent")
        r.cur_open2 = g(cur, "IsOpen")
        local e2 = edge(north, 3, 3); r.toggled_los_ab = e2.los_ab; r.toggled_los_ba = e2.los_ba; r.toggled_ab = e2.ab
        g(cur, "ToggleDoorSilent")
        r.cur_open3 = g(cur, "IsOpen")
        local e3 = edge(north, 3, 3); r.back_los_ab = e3.los_ab; r.back_los_ba = e3.los_ba
      end
      emit(r)
      clearall()
    end
  end
  -- a window curtain made from the curtain tiles (the object type of the sprite decides closed or open)
  killchar(ch)
end
do
  -- the floor container: constructor forms
  local s = at(5, 5)
  local forms = {
    {"new_floor_sq", function() return ItemContainer.new("floor", s, nil) end},
    {"new_floor", function() return ItemContainer.new("floor", nil, nil) end},
    {"new_plain", function() return ItemContainer.new() end},
  }
  for _, f in ipairs(forms) do
    local ok, c = pcall(f[2])
    local r = {kind = "floorcont", form = f[1], ok = ok}
    if ok and c then
      r.type = g(c, "getType"); r.cap = g(c, "getCapacity"); r.eff = g(c, "getEffectiveCapacity", bot)
      for _, w in ipairs({1, 30, 49, 50, 51, 60}) do
        local it = instanceItem("Base.Plank"); pcall(function() it:setActualWeight(w) end)
        r["room_" .. w] = g(c, "hasRoomFor", bot, it)
      end
    else r.err = tostring(c) end
    emit(r)
  end
  -- weight already lying on the square
  for i = 1, 16 do s:AddWorldInventoryItem(instanceItem("Base.Plank"), 0.5, 0.5, 0.0) end
  local ok, c = pcall(function() return ItemContainer.new("floor", s, nil) end)
  local r = {kind = "floorcont_loaded", ok = ok, weight = g(s, "getTotalWeightOfItemsOnFloor")}
  if ok and c then
    for _, w in ipairs({0.5, 1, 2, 3, 3.5}) do
      local it = instanceItem("Base.Plank"); pcall(function() it:setActualWeight(w) end)
      r["room_" .. w] = g(c, "hasRoomFor", bot, it)
    end
  end
  emit(r)
  local wos = s:getWorldObjects()
  for i = wos:size() - 1, 0, -1 do pcall(function() s:removeWorldObject(wos:get(i)) end) end
end
