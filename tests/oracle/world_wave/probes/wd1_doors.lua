-- wd1: doors. M double doors and garage doors: toggle order and spacing in updates; K a character beside a locked door with and without its key (the bot's own square is not used);
-- Z the zombie in the arena (needs --sandbox Zombies=3): does a zombie on the server move toward a door at all.
-- Runs after tests/oracle/doors_containers/probes/lib.lua (its helpers: at, addDoor, newchar, killchar, spawnzombie, clearall, g, emit).
do
  local ch = newchar(6, 7)
  local function st(tag, doors)
    local r = {kind = "wd_multi", tag = tag}
    for i, d in ipairs(doors) do
      r["open" .. i] = g(d, "isOpen"); r["sprite" .. i] = tostring(d:getSprite() and d:getSprite():getName()); r["locked" .. i] = g(d, "isLocked")
    end
    emit(r)
  end
  local function pair(y)
    local a = addDoor(3, y, false, "fixtures_doors_fences_01_104")
    local b = addDoor(3, y + 1, false, "fixtures_doors_fences_01_105")
    a:setLocked(false); b:setLocked(false)
    return a, b
  end
  -- 1. second leaf first, in the same update
  local a, b = pair(3)
  st("dbl_start", {a, b})
  g(b, "ToggleDoor", ch); st("dbl_b_first_same_update", {a, b})
  g(a, "ToggleDoor", ch); st("dbl_then_a_same_update", {a, b})
  clearall()
  -- 2. first leaf, one update, second leaf
  a, b = pair(3)
  g(a, "ToggleDoor", ch); ctx.tick(1); st("dbl_a_after_1_update", {a, b})
  g(b, "ToggleDoor", ch); ctx.tick(1); st("dbl_b_after_1_update", {a, b})
  g(a, "ToggleDoor", ch); ctx.tick(1); st("dbl_a_again", {a, b})
  g(b, "ToggleDoor", ch); ctx.tick(1); st("dbl_b_again", {a, b})
  clearall()
  -- 3. second leaf first, one update apart
  a, b = pair(3)
  g(b, "ToggleDoor", ch); ctx.tick(1); st("dbl_b_first_1_update", {a, b})
  g(a, "ToggleDoor", ch); ctx.tick(1); st("dbl_a_second_1_update", {a, b})
  clearall()
  -- 4. waits of 0 to 30 updates between the leaves (find a limit in time)
  for _, wait in ipairs({0, 1, 2, 5, 10, 30}) do
    a, b = pair(3)
    g(a, "ToggleDoor", ch)
    if wait > 0 then ctx.tick(wait) end
    g(b, "ToggleDoor", ch)
    ctx.tick(1)
    st("dbl_wait_" .. wait, {a, b})
    clearall()
  end
  -- 5. silent toggle and the plain open/close calls
  a, b = pair(3)
  g(b, "ToggleDoorSilent"); st("dbl_b_silent", {a, b})
  g(a, "ToggleDoorSilent"); st("dbl_a_silent_after", {a, b})
  clearall()
  -- 5b. twelve fresh pairs: only the first leaf, 2 updates of rest before and after; then only the second
  for trial = 1, 12 do
    local first = (trial % 2 == 1) and "a" or "b"
    a, b = pair(3)
    ctx.tick(2)
    local leaf = (first == "a") and a or b
    local t0 = ctx.ticks()
    g(leaf, "ToggleDoor", ch)
    ctx.tick(2)
    emit({kind = "wd_trial", trial = trial, leaf = first, tick = t0, open1 = g(a, "isOpen"), open2 = g(b, "isOpen"), spr1 = tostring(a:getSprite():getName()):sub(-3), spr2 = tostring(b:getSprite():getName()):sub(-3)})
    clearall()
  end
  -- 6. garage door of three leaves: every leaf as the first one
  for first = 1, 3 do
    local l1 = addDoor(3, 3, false, "walls_garage_01_0")
    local l2 = addDoor(3, 4, false, "walls_garage_01_1")
    local l3 = addDoor(3, 5, false, "walls_garage_01_2")
    local l = {l1, l2, l3}
    for _, d in ipairs(l) do d:setLocked(false) end
    g(l[first], "ToggleDoor", ch); ctx.tick(1)
    st("garage_first_" .. first, l)
    g(l[(first % 3) + 1], "ToggleDoor", ch); ctx.tick(1)
    st("garage_second_" .. ((first % 3) + 1), l)
    clearall()
  end
  killchar(ch)
end
