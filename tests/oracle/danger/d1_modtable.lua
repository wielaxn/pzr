-- DANGER-PROBE-1: the melee combat modifier and the weapon level the engine reads for each perk level 0 to 10 of the held weapon's skill (server; direct reads).
local function g(o, n, ...)
  local a = {...}
  local ok, v = pcall(function() return o[n](o, unpack(a)) end)
  if ok then return v end
  return "E:" .. tostring(v):sub(1, 60)
end
for _, w in ipairs({{"Base.BaseballBat", "Blunt"}, {"Base.Axe", "Axe"}, {"Base.KitchenKnife", "SmallBlade"}, {"Base.Hammer", "SmallBlunt"}, {"Base.Machete", "LongBlade"}, {"Base.SpearCrafted", "Spear"}, {"Base.Pistol", "Aiming"}}) do
  local p = newp()
  local item = instanceItem(w[1])
  p:getInventory():AddItem(item)
  p:setPrimaryHandItem(item)
  local rows = {}
  for lvl = 0, 10 do
    p:setPerkLevelDebug(Perks[w[2]], lvl)
    rows[#rows + 1] = string.format("%d:wl=%s:mod=%s", lvl, tostring(g(p, "getWeaponLevel")), tostring(g(p, "getMeleeCombatMod")))
  end
  ctx.emit({kind = "mod", item = w[1], perk = w[2], rows = table.concat(rows, " ")})
end
do
  local p = newp()
  ctx.emit({kind = "mod_bare", wl = tostring(g(p, "getWeaponLevel")), mod = tostring(g(p, "getMeleeCombatMod")), fit = tostring(g(p, "getPerkLevel", Perks.Fitness)), str = tostring(g(p, "getPerkLevel", Perks.Strength))})
end
ctx.emit({kind = "end"})
