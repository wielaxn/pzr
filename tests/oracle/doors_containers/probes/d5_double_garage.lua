-- d5: double doors and garage doors: toggling one leaf, the others; sprites before and after; blocking
do
  local ch = newchar(6, 7)
  local function leaf(x, y, name, north) return addDoor(x, y, north, name) end
  local function state(tag, doors, extra)
    local r = {kind = "multi", tag = tag}
    for i, d in ipairs(doors) do
      r["open" .. i] = g(d, "isOpen"); r["sprite" .. i] = tostring(d:getSprite() and d:getSprite():getName()); r["locked" .. i] = g(d, "isLocked")
      r["garage" .. i] = g(d, "isGarageDoor")
    end
    if extra then for k, v in pairs(extra) do r[k] = v end end
    emit(r)
  end
  -- a double door on the west edge of two squares one below the other: sprites with DoubleDoor 1 and 2
  local a, b = leaf(3, 3, "fixtures_doors_fences_01_104", false), leaf(3, 4, "fixtures_doors_fences_01_105", false)
  a:setLocked(false); b:setLocked(false)
  state("double_start", {a, b})
  g(a, "ToggleDoor", ch)
  state("double_after_toggle_first", {a, b})
  g(b, "ToggleDoor", ch)
  state("double_after_toggle_second", {a, b})
  g(a, "ToggleDoorSilent")
  state("double_after_silent_first", {a, b})
  a:setLocked(true)
  state("double_lock_first", {a, b})
  clearall()
  -- a garage door of three leaves
  local l1, l2, l3 = leaf(3, 3, "walls_garage_01_0", false), leaf(3, 4, "walls_garage_01_1", false), leaf(3, 5, "walls_garage_01_2", false)
  for _, d in ipairs({l1, l2, l3}) do d:setLocked(false) end
  state("garage_start", {l1, l2, l3})
  g(l1, "ToggleDoor", ch)
  state("garage_after_toggle_first", {l1, l2, l3})
  g(l2, "ToggleDoor", ch)
  state("garage_after_toggle_second", {l1, l2, l3})
  clearall()
  killchar(ch)
end
