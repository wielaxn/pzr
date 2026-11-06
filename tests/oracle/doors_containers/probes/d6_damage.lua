-- d6: damage to doors, windows and barricades: direct damage calls, weapon hits by weapon, what is left when the health reaches zero
do
  local ch = newchar(6, 7)
  local function squareobjs(s)
    local t, objs = {}, s:getObjects()
    for i = 0, objs:size() - 1 do t[#t + 1] = tostring(objs:get(i):getObjectName()) end
    return table.concat(t, "|")
  end
  -- direct damage to a door until it breaks
  do
    local d, s = addDoor(3, 3, true)
    d:setLocked(false)
    emit({kind = "dmg_door_start", hp = g(d, "getHealth"), objs = squareobjs(s)})
    for k = 1, 6 do
      local r = g(d, "Damage", 100)
      emit({kind = "dmg_door", k = k, ret = r, hp = g(d, "getHealth"), objs = squareobjs(s), open = g(d, "isOpen")})
    end
    clearall()
  end
  -- weapon hits on a door: one hit per weapon, then the number of hits to break it
  for _, w in ipairs({"Base.Axe", "Base.BaseballBat", "Base.Crowbar", "Base.Hammer", "Base.Sledgehammer", "Base.HandAxe", "Base.KitchenKnife", "Base.Plank", "Base.Pistol", "Base.PickAxe"}) do
    local d, s = addDoor(3, 3, true)
    d:setLocked(false)
    local wi = instanceItem(w)
    local r = {kind = "weapon_door", weapon = w, ok = wi ~= nil}
    if wi then
      r.doordmg = g(wi, "getDoorDamage"); r.treedmg = g(wi, "getTreeDamage"); r.maxdmg = g(wi, "getMaxDamage"); r.mindmg = g(wi, "getMinDamage"); r.cond = g(wi, "getCondition")
      pcall(function() ch:setPrimaryHandItem(wi) end)
      r.hp0 = g(d, "getHealth")
      r.ret = g(d, "WeaponHit", ch, wi)
      r.hp1 = g(d, "getHealth")
      r.hits = 1
      for k = 2, 80 do
        if g(d, "getHealth") <= 0 or not d:getSquare() then break end
        g(d, "WeaponHit", ch, wi); r.hits = k
        local objs = s:getObjects(); local found = false
        for i = 0, objs:size() - 1 do if objs:get(i) == d then found = true end end
        if not found then r.gone_at = k; break end
      end
      r.hp_end = g(d, "getHealth")
    end
    emit(r)
    clearall()
  end
  -- windows: damage until smashed
  do
    local w, s = addWindow(3, 3, true)
    for k = 1, 4 do
      local r = g(w, "Damage", 20)
      emit({kind = "dmg_window", k = k, ret = r, hp = g(w, "getHealth"), smashed = g(w, "isSmashed"), objs = squareobjs(s)})
    end
    clearall()
  end
  -- a barricade: hit by a weapon; the door behind it
  do
    local d, s = addDoor(3, 3, true)
    d:setLocked(false)
    local b = IsoBarricade.AddBarricadeToObject(d, false)
    for k = 1, 4 do b:addPlank(ch, instanceItem("Base.Plank")) end
    local axe = instanceItem("Base.Axe")
    for k = 1, 4 do
      local r = {kind = "dmg_barricade", k = k, hp_before = g(b, "getHealth"), planks_before = g(b, "getNumPlanks")}
      r.ret = g(b, "WeaponHit", ch, axe)
      r.hp_after = g(b, "getHealth"); r.planks_after = g(b, "getNumPlanks"); r.door_hp = g(d, "getHealth")
      emit(r)
    end
    clearall()
  end
  killchar(ch)
end
