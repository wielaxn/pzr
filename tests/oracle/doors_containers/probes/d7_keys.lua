-- d7: who can open a locked door: keys (matching, other, on a ring), the side the character stands on (arena doors have the same outdoor floor on both sides; map doors of buildings have a room on one side)
do
  local ch = newchar(6, 7)
  local function attempt(tag, lockfn, setup_inv, x, y, north)
    local d = addDoor(3, 3, north)
    d:setLocked(false); d:setLockedByKey(false)
    lockfn(d)
    pcall(function() d:setKeyId(4711) end)
    local inv = ch:getInventory(); inv:clear()
    setup_inv(inv)
    ch:setX(OX + x + 0.5); ch:setY(OY + y + 0.5)
    local before = d:IsOpen()
    g(d, "ToggleDoor", ch)
    emit({kind = "key_try", tag = tag, north = north, before = before, after = d:IsOpen(), locked_after = g(d, "isLocked"), lbk_after = g(d, "isLockedByKey")})
    clearall()
  end
  local function key(id) return function(inv) local k = instanceItem("Base.Key1"); k:setKeyId(id); inv:AddItem(k) end end
  local function ring(id) return function(inv)
    local kr = instanceItem("Base.KeyRing"); local k = instanceItem("Base.Key1"); k:setKeyId(id)
    pcall(function() kr:getInventory():AddItem(k) end); inv:AddItem(kr) end end
  local none = function(inv) end
  local locks = {{"locked", function(d) d:setLocked(true) end}, {"lbk", function(d) d:setLockedByKey(true) end}}
  for _, lk in ipairs(locks) do
    attempt(lk[1] .. "_nokey", lk[2], none, 3, 4, true)
    attempt(lk[1] .. "_key_match", lk[2], key(4711), 3, 4, true)
    attempt(lk[1] .. "_key_other", lk[2], key(4712), 3, 4, true)
    attempt(lk[1] .. "_ring_match", lk[2], ring(4711), 3, 4, true)
    attempt(lk[1] .. "_ring_other", lk[2], ring(4712), 3, 4, true)
    attempt(lk[1] .. "_nokey_south", lk[2], none, 3, 3, true)
    attempt(lk[1] .. "_nokey_north", lk[2], none, 3, 2, true)
    attempt(lk[1] .. "_nokey_far", lk[2], none, 7, 7, true)
    attempt(lk[1] .. "_key_far", lk[2], key(4711), 7, 7, true)
  end
  killchar(ch)
end
-- map doors with a room on one side: lock by key, stand on each side without a key, try to open
do
  local ch = newchar(6, 7)
  local tried = 0
  for dx = -60, 60 do for dy = -60, 60 do
    if tried < 14 then
      local s = cell:getGridSquare(px + dx, py + dy, 0)
      if s then
        local objs = s:getObjects()
        for i = 0, objs:size() - 1 do
          local o = objs:get(i)
          if tried < 14 and instanceof(o, "IsoDoor") and not o:IsOpen() then
            local north = o:getNorth()
            local a = s
            local b = cell:getGridSquare(s:getX() + (north and 0 or -1), s:getY() + (north and -1 or 0), 0)
            if b and ((a:getRoom() ~= nil) ~= (b:getRoom() ~= nil)) then
              tried = tried + 1
              local inside, outside = a, b
              if b:getRoom() ~= nil then inside, outside = b, a end
              local saved_l, saved_k = o:isLocked(), o:isLockedByKey()
              for _, side in ipairs({"inside", "outside"}) do
                for _, lock in ipairs({"locked", "lbk"}) do
                  o:setLocked(false); o:setLockedByKey(false)
                  if lock == "locked" then o:setLocked(true) else o:setLockedByKey(true) end
                  ch:getInventory():clear()
                  local sq = (side == "inside") and inside or outside
                  ch:setX(sq:getX() + 0.5); ch:setY(sq:getY() + 0.5); ch:setZ(0)
                  local before = o:IsOpen()
                  g(o, "ToggleDoor", ch)
                  local r = {kind = "mapdoor_try", x = s:getX(), y = s:getY(), north = north, side = side, lock = lock, before = before, after = o:IsOpen(),
                             exterior = g(o, "isExteriorDoor", ch), charroom = ch:getCurrentSquare() ~= nil and ch:getCurrentSquare():getRoom() ~= nil, outdoor_flag = g(sq, "isOutside")}
                  emit(r)
                  if o:IsOpen() then o:ToggleDoorSilent() end
                end
              end
              o:setLocked(saved_l); o:setLockedByKey(saved_k)
            end
          end
        end
      end
    end
  end end
  emit({kind = "mapdoor_end", tried = tried})
  killchar(ch)
end
