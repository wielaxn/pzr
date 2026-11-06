-- d1: a door in every state on a clear block: object readings, what its edge blocks (walking, reach, line of sight), toggling by a character
do
  local ch = newchar(7, 7)
  local function readobj(d)
    return {open = g(d, "isOpen"), locked = g(d, "isLocked"), lbk = g(d, "isLockedByKey"), hp = g(d, "getHealth"), mhp = g(d, "getMaxHealth"),
            bar = g(d, "isBarricaded"), baro = g(d, "isBarricadeAllowed"), blk = g(d, "isBlocked"), north = g(d, "getNorth"), garage = g(d, "isGarageDoor"),
            ext = g(d, "isExteriorDoor"), obstructed = g(d, "isObstructed"), sprite = tostring(d:getSprite() and d:getSprite():getName()), opensprite = g(d, "getOpenSprite")}
  end
  local function edge(north, x, y)
    -- the door is on square (x,y); the far side is (x,y-1) for a north edge, (x-1,y) for a west edge
    local a = at(x, y)
    local bx, by = x, y
    if north then by = y - 1 else bx = x - 1 end
    local b = at(bx, by)
    return {
      ab = g(a, "isBlockedTo", b), ba = g(b, "isBlockedTo", a),
      reach_ab = g(a, "canReachTo", b), reach_ba = g(b, "canReachTo", a),
      doorTo_ab = g(a, "isDoorTo", b), doorTo_ba = g(b, "isDoorTo", a),
      doorBlk_ab = g(a, "isDoorBlockedTo", b), doorBlk_ba = g(b, "isDoorBlockedTo", a),
      los_ab = los(x, y, bx, by, false), los_ba = los(bx, by, x, y, false), los_ab_ign = los(x, y, bx, by, true),
      closedOnEdge = g(a, "hasClosedDoorOnEdge", north and 1 or 0), openOnEdge = g(a, "hasOpenDoorOnEdge", north and 1 or 0),
    }
  end
  local function row(tag, north, d, extra)
    local r = {kind = "door_state", tag = tag, north = north}
    for k, v in pairs(readobj(d)) do r["o_" .. k] = v end
    for k, v in pairs(edge(north, 3, 3)) do r["e_" .. k] = v end
    if extra then for k, v in pairs(extra) do r[k] = v end end
    emit(r)
  end
  for _, north in ipairs({true, false}) do
    local d = addDoor(3, 3, north)
    row("closed", north, d)
    d:setLocked(true); row("locked", north, d)
    d:setLocked(false)
    d:setLockedByKey(true); row("lockedbykey", north, d)
    d:setLockedByKey(false)
    d:ToggleDoorSilent(); row("open", north, d)
    d:ToggleDoorSilent(); row("closed_again", north, d)
    -- barricades
    local okb, bar = pcall(function() return IsoBarricade.AddBarricadeToObject(d, true) end)
    emit({kind = "barricade_made", north = north, ok = okb, bar = tostring(bar)})
    clearall()
  end
  killchar(ch)
end
