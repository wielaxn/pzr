-- d3: using a door: toggling by a character with and without the key, force-locked sprites, double and garage doors, health of every door sprite, paths
do
  local function health_row(name, north)
    local s = at(1, 1)
    local ok, d = pcall(function() return IsoDoor.new(cell, s, getSprite(name), north) end)
    if not ok or not d then return {kind = "door_sprite", sprite = name, ok = false} end
    local r = {kind = "door_sprite", sprite = name, ok = true, hp = g(d, "getHealth"), mhp = g(d, "getMaxHealth"), open = g(d, "isOpen"), locked = g(d, "isLocked"),
               lbk = g(d, "isLockedByKey"), garage = g(d, "isGarageDoor"), baro = g(d, "isBarricadeAllowed"), north = g(d, "getNorth"), opensprite = g(d, "getOpenSprite"),
               breaksound = g(d, "getBreakSound"), thumpsound = g(d, "getThumpSound"), soundprefix = g(d, "getSoundPrefix"), forcelocked = g(d, "isForceLocked"), ext = g(d, "isExterior")}
    return r
  end
  -- 1. health and flags of every door sprite of the survey (read from the list the driver gives in DOORSPRITES, when present)
  local lines = ctx.read_lines("doorsprites.txt")
  for _, ln in ipairs(lines or {}) do
    local name, nflag = string.match(ln, "^(%S+)%s+(%S+)")
    if name then emit(health_row(name, nflag == "N")) end
  end
  -- 2. toggling by a character
  local ch = newchar(6, 7)
  local key = instanceItem("Base.Key1")
  for _, north in ipairs({true, false}) do
    local variants = {
      {"plain", function(d) end},
      {"locked", function(d) d:setLocked(true) end},
      {"lockedbykey", function(d) d:setLockedByKey(true) end},
      {"locked_and_lbk", function(d) d:setLocked(true); d:setLockedByKey(true) end},
    }
    for _, v in ipairs(variants) do
      for _, withkey in ipairs({false, true}) do
        local d = addDoor(3, 3, north)
        v[2](d)
        pcall(function() d:setKeyId(4711) end)
        local inv = ch:getInventory()
        inv:clear()
        if withkey then
          local k = instanceItem("Base.Key1"); pcall(function() k:setKeyId(4711) end); inv:AddItem(k)
        end
        local r = {kind = "door_toggle", north = north, variant = v[1], key = withkey, keyid = g(d, "getKeyId"), before_open = d:IsOpen(), before_locked = g(d, "isLocked"), before_lbk = g(d, "isLockedByKey")}
        r.haveKey = g(d, "haveKey")
        r.checkKey = g(d, "checkKeyId", 4711, ch)
        r.couldBeOpen = g(d, "couldBeOpen", ch)
        r.ret = g(d, "ToggleDoor", ch)
        r.after_open = d:IsOpen(); r.after_locked = g(d, "isLocked"); r.after_lbk = g(d, "isLockedByKey")
        r.ret2 = g(d, "ToggleDoor", ch)
        r.after2_open = d:IsOpen()
        emit(r)
        clearall()
      end
    end
  end
  killchar(ch)
  -- 3. sprite-forced locks (the survey lists sprites with forceLocked)
  -- 4. paths through a door of a sealed 5 by 5 room: closed, open, locked, barricaded (4 planks), metal; zombie and player; from outside and inside
  local function room(state, from_inside)
    -- west wall of the room is a line of walls at x = 3 (edges W of squares x = 3, y = 1..5) with the door at y = 3
    for y = 1, 5 do if y ~= 3 then addWall(3, y, false) end end
    for x = 3, 6 do addWall(x, 1, true); addWall(x, 6, true) end
    for y = 1, 5 do addWall(7, y, false) end
    local d = addDoor(3, 3, false)
    local ch2 = newchar(6, 7)
    if state == "open" then d:ToggleDoorSilent()
    elseif state == "locked" then d:setLocked(true)
    elseif state == "planks" then local b = IsoBarricade.AddBarricadeToObject(d, false); for k = 1, 4 do b:addPlank(ch2, instanceItem("Base.Plank")) end
    elseif state == "planks1" then local b = IsoBarricade.AddBarricadeToObject(d, false); b:addPlank(ch2, instanceItem("Base.Plank"))
    elseif state == "metal" then local b = IsoBarricade.AddBarricadeToObject(d, false); b:addMetal(ch2, instanceItem("Base.SheetMetal"))
    elseif state == "planks_opp" then local b = IsoBarricade.AddBarricadeToObject(d, true); for k = 1, 4 do b:addPlank(ch2, instanceItem("Base.Plank")) end
    end
    killchar(ch2)
    ctx.tick(2)
    return d
  end
  for _, state in ipairs({"closed", "open", "locked", "planks1", "planks", "planks_opp", "metal"}) do
    room(state)
    for _, kind in ipairs({"zombie", "player"}) do
      -- outside (x = 1) to inside (x = 5), and inside to outside
      local res1, len1, t1 = pathlen(kind, 1, 3, 5, 3)
      local res2, len2, t2 = pathlen(kind, 5, 3, 1, 3)
      emit({kind = "door_path", state = state, actor = kind, out_in = res1, len_out_in = len1, ticks_out_in = t1, in_out = res2, len_in_out = len2, ticks_in_out = t2})
    end
    clearall()
  end
end
