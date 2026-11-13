-- t3: forcing doors and windows and chopping trees by trait, the fracture draw of a fall with more draws, and how a trait is named from Lua (lib.lua joined first).
do
local ctx = ...
local TR = TR
local S = CharacterStat
TR.setm(4.5)
TR.row({kind = "t3_start"})

-- N. naming: how the registry resolves a trait name from Lua
TR.try("N", function()
  for _, nm in ipairs({"base:formerscout", "formerscout", "Formerscout", "BASE:Formerscout", "FORMERSCOUT", "out of shape", "Out of Shape", "base:out of shape"}) do
    local ok, t = pcall(function() return CharacterTrait.get(ResourceLocation.of(nm)) end)
    local p = TR.newp(false)
    local has, has2 = nil, nil
    if ok and t then pcall(function() p:getCharacterTraits():add(t) end) has = tostring(p:hasTrait(t)) end
    local ok2, h2 = pcall(function() return p:hasTrait(nm) end)
    TR.row({kind = "N", name = nm, resolved = ok and tostring(t) or "ERR", has_after_add = has, hasTrait_string = ok2 and tostring(h2) or "ERR:" .. tostring(h2):sub(1, 60)})
  end
end)

-- D. a door, a window and a tree near the spawn: forcing chance and damage by trait, tree damage
local function find(class, r)
  local bot = TR.bot
  for rr = 1, r do for dx = -rr, rr do for dy = -rr, rr do
    if math.max(math.abs(dx), math.abs(dy)) == rr then
      local s = getCell():getGridSquare(math.floor(bot:getX()) + dx, math.floor(bot:getY()) + dy, 0)
      if s then
        local objs = s:getObjects()
        for i = 0, objs:size() - 1 do local o = objs:get(i) if instanceof(o, class) then return o, s end end
      end
    end end end end
end
local door, window, tree = find("IsoDoor", 60), find("IsoWindow", 60), find("IsoTree", 60)
TR.row({kind = "D0", door = door ~= nil, window = window ~= nil, tree = tree ~= nil})
TR.try("D", function()
  for _, name in ipairs({"none", "burglar"}) do
    local p = TR.give(TR.newp(false), name == "none" and {} or TR.set(name))
    if door then
      local c = TR.g(door, "getBaseForceOpenChance", p)
      local h0 = TR.g(door, "getHealth")
      local drops = 0
      for _ = 1, 600 do
        local h = door:getHealth()
        pcall(function() door:forceStruggleDamage(p) end)
        if door:getHealth() < h then drops = drops + 1 end
        door:setHealth(h)
      end
      TR.row({kind = "D", obj = "door", trait = name, chance = c, health0 = h0, N = 600, damaged = drops})
    end
    if window then
      local c = TR.g(window, "getBaseForceOpenChance", p)
      local drops = 0
      for _ = 1, 600 do
        local h = window:getHealth()
        pcall(function() window:forceStruggleDamage(p) end)
        if window:getHealth() < h then drops = drops + 1 end
        window:setHealth(h)
      end
      TR.row({kind = "D", obj = "window", trait = name, chance = c, N = 600, damaged = drops})
    end
  end
end)
TR.try("T", function()
  if not tree then return end
  local axe = instanceItem("Base.Axe")
  for _, name in ipairs({"none", "axeman"}) do
    local p = TR.give(TR.newp(false), name == "none" and {} or TR.set(name))
    p:setPrimaryHandItem(axe)
    tree:setHealth(500)
    local h0 = tree:getHealth()
    local ok, e = pcall(function() tree:WeaponHit(p, axe) end)
    TR.row({kind = "T", trait = name, h0 = h0, h1 = tree:getHealth(), err = (not ok) and tostring(e):sub(1, 100) or nil, treedmg = TR.g(axe, "getTreeDamage")})
    tree:setHealth(500)
  end
end)

-- R. fall fracture draw with more falls: speed 3.0, load ratio 0.5, 1200 falls per trait
TR.try("R", function()
  local names = { "none", "underweight", "overweight", "very underweight", "obese", "emaciated" }
  for _, name in ipairs(names) do
    local p = TR.give(TR.newp(false), name == "none" and {} or TR.set(name))
    local inv = p:getInventory()
    local k = 0
    while inv:getCapacityWeight() < 0.25 * p:getMaxWeight() and k < 80 do inv:AddItem("Base.Axe") k = k + 1 end
    local bd = p:getBodyDamage()
    local N, fr, falls, deep, stiff, sum = 1200, 0, 0, 0, 0, 0
    for i = 1, N do
      bd:RestoreToFullHealth()
      local before = bd:getOverallBodyHealth()
      local ok = pcall(function() p:DoLand(3.0) end)
      if ok then
        falls = falls + 1
        sum = sum + (before - bd:getOverallBodyHealth())
        local f = 0
        for j = 0, 16 do
          local part = bd:getBodyPart(BodyPartType.FromIndex(j))
          if part:getFractureTime() > 0 then f = f + 1 end
          if part:isDeepWounded() then deep = deep + 1 end
          if part:getStiffness() >= 100 then stiff = stiff + 1 end
        end
        fr = fr + f
      end
    end
    TR.row({kind = "R", trait = name, falls = falls, fractures = fr, deep = deep, stiff = stiff, meanloss = sum / math.max(falls, 1), ratio = inv:getCapacityWeight() / inv:getMaxWeight()})
  end
end)
TR.row({kind = "t3_end"})
end
