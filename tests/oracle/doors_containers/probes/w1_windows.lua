-- w1: a window in every state: object readings, what its edge blocks, climbing, smashing, curtains, barricades, health of every window sprite, paths
do
  local function wsprite_row(name, north)
    local s = at(1, 1)
    local ok, w = pcall(function() return IsoWindow.new(cell, s, getSprite(name), north) end)
    if not ok or not w then return {kind = "win_sprite", sprite = name, ok = false} end
    return {kind = "win_sprite", sprite = name, ok = true, hp = g(w, "getHealth"), open = g(w, "isOpen"), locked = g(w, "isLocked"), perma = g(w, "isPermaLocked"),
            invinc = g(w, "isInvincible"), smashed = g(w, "isSmashed"), glassRemoved = g(w, "isGlassRemoved"), baro = g(w, "isBarricadeAllowed"), north = g(w, "getNorth"),
            opensprite = g(w, "getOpenSprite"), smashedsprite = g(w, "getSmashedSprite")}
  end
  local lines = ctx.read_lines("windowsprites.txt")
  for _, ln in ipairs(lines or {}) do
    local name, nflag = string.match(ln, "^(%S+)%s+(%S+)")
    if name then emit(wsprite_row(name, nflag == "N")) end
  end
  local ch = newchar(6, 7)
  local function readobj(w)
    return {open = g(w, "isOpen"), locked = g(w, "isLocked"), perma = g(w, "isPermaLocked"), invinc = g(w, "isInvincible"), smashed = g(w, "isSmashed"), glass = g(w, "isGlassRemoved"),
            hp = g(w, "getHealth"), bar = g(w, "isBarricaded"), blocked = g(w, "isBlocked"), canopen = g(w, "canOpen", ch), climb = g(w, "canClimbThrough", ch), curt = g(w, "HasCurtains"),
            sprite = tostring(w:getSprite() and w:getSprite():getName())}
  end
  local function edge(north, x, y)
    local a = at(x, y)
    local bx, by = x, y
    if north then by = y - 1 else bx = x - 1 end
    local b = at(bx, by)
    return {ab = g(a, "isBlockedTo", b), ba = g(b, "isBlockedTo", a), reach_ab = g(a, "canReachTo", b), reach_ba = g(b, "canReachTo", a),
            winTo_ab = g(a, "isWindowTo", b), winTo_ba = g(b, "isWindowTo", a), winBlk_ab = g(a, "isWindowBlockedTo", b), winBlk_ba = g(b, "isWindowBlockedTo", a),
            hop_ab = g(a, "isHoppableTo", b), hop_ba = g(b, "isHoppableTo", a),
            los_ab = los(x, y, bx, by, false), los_ba = los(bx, by, x, y, false)}
  end
  local function row(tag, north, w, extra)
    local r = {kind = "win_state", tag = tag, north = north}
    for k, v in pairs(readobj(w)) do r["o_" .. k] = v end
    for k, v in pairs(edge(north, 3, 3)) do r["e_" .. k] = v end
    if extra then for k, v in pairs(extra) do r[k] = v end end
    emit(r)
  end
  for _, north in ipairs({true, false}) do
    local w = addWindow(3, 3, north)
    row("closed", north, w)
    w:setIsLocked(true); row("locked", north, w); w:setIsLocked(false)
    w:setPermaLocked(true); row("permalocked", north, w); w:setPermaLocked(false)
    local r1 = g(w, "ToggleWindow", ch); row("toggled_open", north, w, {ret = r1})
    local r2 = g(w, "ToggleWindow", ch); row("toggled_closed", north, w, {ret = r2})
    w:setSmashed(true); row("setSmashed", north, w); w:setSmashed(false)
    clearall()
    local w2 = addWindow(3, 3, north)
    g(w2, "smashWindow", true); row("smashWindow_true", north, w2)
    g(w2, "setGlassRemoved", true); row("glass_removed", north, w2)
    clearall()
    local w3 = addWindow(3, 3, north)
    g(w3, "smashWindow", false); row("smashWindow_false", north, w3)
    clearall()
    -- barricaded
    local w4 = addWindow(3, 3, north)
    local b = IsoBarricade.AddBarricadeToObject(w4, false)
    row("barricade_empty", north, w4)
    b:addPlank(ch, instanceItem("Base.Plank")); row("barricade_1plank", north, w4)
    for k = 2, 4 do b:addPlank(ch, instanceItem("Base.Plank")) end; row("barricade_4planks", north, w4)
    clearall()
    local w5 = addWindow(3, 3, north)
    local b5 = IsoBarricade.AddBarricadeToObject(w5, false)
    b5:addMetal(ch, instanceItem("Base.SheetMetal")); row("barricade_metal", north, w5)
    clearall()
    local w6 = addWindow(3, 3, north)
    w6:ToggleWindow(ch)
    local b6 = IsoBarricade.AddBarricadeToObject(w6, false)
    b6:addPlank(ch, instanceItem("Base.Plank")); row("open_with_plank", north, w6)
    clearall()
    -- curtains: the sheet curtain made by addSheet on the indoor side, opened and closed
    local w7 = addWindow(3, 3, north)
    local okc, e = pcall(function() w7:addSheet(ch) end)
    row("addSheet", north, w7, {ok = okc, err = okc and "" or tostring(e)})
    clearall()
  end
  killchar(ch)
  -- smash by thumps: zombie hits on a window until it breaks (one thumper; the strength is the sandbox default)
  do
    local w = addWindow(3, 3, true)
    local z = spawnzombie(3, 4)
    if z then
      pcall(function() z:setThumpTarget(w) end)
      for hit = 1, 40 do
        local before = g(w, "getHealth")
        pcall(function() w:Thump(z) end)
        emit({kind = "win_thump", hit = hit, before = before, after = g(w, "getHealth"), smashed = g(w, "isSmashed")})
        if g(w, "isSmashed") == true then break end
      end
      killchar(z)
    end
    clearall()
  end
  -- paths through a window of a sealed room: closed, open, smashed, glass removed, barricaded, locked; zombie and player
  local function room(state)
    for y = 1, 5 do if y ~= 3 then addWall(3, y, false) end end
    for x = 3, 6 do addWall(x, 1, true); addWall(x, 6, true) end
    for y = 1, 5 do addWall(7, y, false) end
    local w = addWindow(3, 3, false)
    local c2 = newchar(6, 7)
    if state == "open" then w:ToggleWindow(c2)
    elseif state == "smashed" then w:smashWindow(false)
    elseif state == "glass_removed" then w:smashWindow(false); w:setGlassRemoved(true)
    elseif state == "locked" then w:setIsLocked(true)
    elseif state == "planks" then local b = IsoBarricade.AddBarricadeToObject(w, false); for k = 1, 4 do b:addPlank(c2, instanceItem("Base.Plank")) end
    elseif state == "open_planks" then w:ToggleWindow(c2); local b = IsoBarricade.AddBarricadeToObject(w, false); b:addPlank(c2, instanceItem("Base.Plank"))
    end
    killchar(c2)
    ctx.tick(2)
  end
  for _, state in ipairs({"closed", "open", "smashed", "glass_removed", "locked", "planks", "open_planks"}) do
    room(state)
    for _, kind in ipairs({"zombie", "player"}) do
      local res1, len1, t1 = pathlen(kind, 1, 3, 5, 3)
      local res2, len2, t2 = pathlen(kind, 5, 3, 1, 3)
      emit({kind = "win_path", state = state, actor = kind, out_in = res1, len_out_in = len1, in_out = res2, len_in_out = len2})
    end
    clearall()
  end
end
