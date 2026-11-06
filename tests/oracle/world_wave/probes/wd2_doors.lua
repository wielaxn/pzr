-- wd2: does ToggleDoor depend on where the character stands, on the time since the door was placed, on which leaf. Runs after the doors library (wd_all prefix).
do
  local function trial(tag, doorsprite, y, cx, cy, wait)
    local ch = newchar(cx, cy)
    local d = addDoor(3, y, false, doorsprite)
    d:setLocked(false)
    if wait > 0 then ctx.tick(wait) end
    local before = g(d, "isOpen")
    g(d, "ToggleDoor", ch)
    ctx.tick(1)
    local after = g(d, "isOpen")
    emit({kind = "wd2", tag = tag, y = y, cx = cx, cy = cy, wait = wait, before = before, after = after, ok = (before ~= after)})
    killchar(ch)
    clearall()
  end
  -- plain single door: character beside it, 1 to 6 squares east, wait 0 and 2
  for _, dist in ipairs({1, 2, 4, 6}) do
    for _, wait in ipairs({0, 2}) do
      for rep = 1, 5 do trial("single_d" .. dist, nil, 5, 3 + dist, 5, wait) end
    end
  end
  -- the leaves of a double door: north leaf, south leaf, character at the leaf's own row
  for _, leaf in ipairs({{"fixtures_doors_fences_01_104", 3}, {"fixtures_doors_fences_01_105", 4}}) do
    for rep = 1, 8 do trial("double_" .. leaf[2], leaf[1], leaf[2], 5, leaf[2], 2) end
  end
  -- the same door, toggled twice in a row with a rest of 0, 1, 3, 10 updates
  for _, rest in ipairs({0, 1, 3, 10}) do
    for rep = 1, 5 do
      local ch = newchar(5, 5)
      local d = addDoor(3, 5, false)
      d:setLocked(false)
      ctx.tick(2)
      g(d, "ToggleDoor", ch)
      if rest > 0 then ctx.tick(rest) end
      local mid = g(d, "isOpen")
      g(d, "ToggleDoor", ch)
      ctx.tick(1)
      emit({kind = "wd2_twice", rest = rest, mid = mid, after = g(d, "isOpen")})
      killchar(ch)
      clearall()
    end
  end
end
