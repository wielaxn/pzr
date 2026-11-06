-- d8: damage of single weapon hits on a door, a window and a barricade: the change of health per hit, many fresh doors per weapon, and planks lost on a barricade
do
  local ch = newchar(6, 7)
  local weapons = {"Base.Axe", "Base.Crowbar", "Base.Hammer", "Base.BaseballBat", "Base.Sledgehammer", "Base.HandAxe", "Base.KitchenKnife", "Base.PickAxe"}
  for _, w in ipairs(weapons) do
    local deltas = {}
    local wi = instanceItem(w)
    pcall(function() ch:setPrimaryHandItem(wi) end)
    for rep = 1, 12 do
      local d, s = addDoor(3, 3, true)
      d:setLocked(false)
      local seq = {}
      for k = 1, 10 do
        local before = g(d, "getHealth")
        g(d, "WeaponHit", ch, wi)
        local after = g(d, "getHealth")
        seq[#seq + 1] = before - after
        if after <= 0 then break end
      end
      deltas[#deltas + 1] = table.concat(seq, ",")
      clearall()
    end
    emit({kind = "door_hits", weapon = w, doordmg = g(wi, "getDoorDamage"), cond = g(wi, "getCondition"), seqs = table.concat(deltas, ";")})
  end
  -- a window hit by weapons
  for _, w in ipairs({"Base.Axe", "Base.BaseballBat", "Base.Hammer"}) do
    local wi = instanceItem(w)
    local deltas = {}
    for rep = 1, 6 do
      local win = addWindow(3, 3, true)
      local seq = {}
      for k = 1, 6 do
        local before = g(win, "getHealth")
        g(win, "WeaponHit", ch, wi)
        seq[#seq + 1] = tostring(before - g(win, "getHealth")) .. (g(win, "isSmashed") and "s" or "")
        if g(win, "isSmashed") == true then break end
      end
      deltas[#deltas + 1] = table.concat(seq, ",")
      clearall()
    end
    emit({kind = "window_hits", weapon = w, seqs = table.concat(deltas, ";")})
  end
  -- barricade of four planks (condition 10, level 0) hit until it is gone
  for _, w in ipairs({"Base.Axe", "Base.BaseballBat", "Base.Hammer", "Base.Sledgehammer"}) do
    local wi = instanceItem(w)
    for rep = 1, 2 do
      local d = addDoor(3, 3, true)
      d:setLocked(false)
      local b = IsoBarricade.AddBarricadeToObject(d, false)
      for k = 1, 4 do b:addPlank(ch, instanceItem("Base.Plank")) end
      local seq = {}
      for k = 1, 60 do
        g(b, "WeaponHit", ch, wi)
        seq[#seq + 1] = tostring(g(b, "getHealth")) .. "/" .. tostring(g(b, "getNumPlanks"))
        if g(b, "getNumPlanks") == 0 then break end
      end
      emit({kind = "barricade_hits", weapon = w, rep = rep, door_hp = g(d, "getHealth"), door_barricaded = g(d, "isBarricaded"), seq = table.concat(seq, " ")})
      clearall()
    end
  end
  -- direct damage on the other objects
  do
    local d = addDoor(3, 3, true)
    local b = IsoBarricade.AddBarricadeToObject(d, false)
    for k = 1, 4 do b:addPlank(ch, instanceItem("Base.Plank")) end
    local seq = {}
    for k = 1, 8 do seq[#seq + 1] = tostring(g(b, "Damage", 100)) .. ":" .. tostring(g(b, "getHealth")) .. "/" .. tostring(g(b, "getNumPlanks")) end
    emit({kind = "barricade_damage", seq = table.concat(seq, " ")})
    clearall()
    local d2 = addDoor(3, 3, true)
    local seq2 = {}
    for k = 1, 3 do seq2[#seq2 + 1] = tostring(g(d2, "Hit", ch, 100)) .. ":" .. tostring(g(d2, "getHealth")) end
    emit({kind = "door_hit_call", seq = table.concat(seq2, " ")})
    clearall()
  end
  killchar(ch)
end
