-- ev1: why the first evolved-recipe run refused poisonous ingredients (and powdered onion on pizza) while later runs did not.
local sm = getScriptManager()
local sqf = freeSquare(true)
local function newp() return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), sqf:getX() + 0.5, sqf:getY() + 0.5, 0) end
local PAIRS = {{"FruitSalad", "BerryGeneric4"}, {"Roasted Vegetables", "MushroomGeneric2"}, {"Stir fry", "MushroomGeneric2"}, {"Oatmeal", "BerryGeneric4"}, {"Pizza", "PowderedOnion"}, {"Salad", "BerryGeneric4"}}
local function sig(b)
  local h = 0
  pcall(function() h = b:getHungerChange() end)
  local n = 0
  pcall(function() n = b:getExtraItems():size() end)
  return h * 1000 + n
end
local function names(l) local t = {} for i = 0, l:size() - 1 do t[#t + 1] = tostring(l:get(i)) end table.sort(t) return table.concat(t, ",") end
local function traitsOf(p)
  local t = {}
  pcall(function()
    local tr = p:getCharacterTraits():getKnownTraits()
    for i = 0, tr:size() - 1 do t[#t + 1] = tostring(tr:get(i)) end
  end)
  table.sort(t)
  return table.concat(t, ",")
end
local function level(p, perk) local ok, v = pcall(function() return p:getPerkLevel(perk) end) return ok and v or -1 end
for _, pr in ipairs(PAIRS) do
 local okp, errp = pcall(function()
  local recipe = sm:getEvolvedRecipe(pr[1])
  if not recipe then ctx.emit({kind="ev1_skip", recipe=pr[1]}) else
    local baseFull = tostring(recipe:getBaseItem())
    local entry = recipe:getItemsList():get(pr[2])
    local usedFull = entry and entry:getFullType() or ("Base." .. pr[2])
    local res = {accepted=0, refused=0}
    local rows = {}
    for k = 1, 60 do
      local p = newp()
      if k > 30 then pcall(function() p:setPerkLevelDebug(Perks.PlantScavenging, (k - 30) % 11) end) end
      local base, used = instanceItem(baseFull), instanceItem(usedFull)
      local power = used:getPoisonPower()
      local h0 = sig(base)
      local ok, ret = pcall(function() return recipe:addItem(base, used, p) end)
      local changed = math.abs(sig(base) - h0) > 1e-9 or (ok and ret ~= nil)
      if changed then res.accepted = res.accepted + 1 else res.refused = res.refused + 1 end
      rows[#rows + 1] = {changed=changed, power=power, forage=level(p, Perks.PlantScavenging), cook=level(p, Perks.Cooking), traits=traitsOf(p), prof=(function() local ok2, v = pcall(function() return tostring(p:getDescriptor():getCharacterProfession()) end) return ok2 and v or "?" end)()}
    end
    ctx.emit({kind="ev1", recipe=pr[1], ingredient=pr[2], base=baseFull, used=usedFull, res=res, rows=rows})
  end
 end)
 if not okp then ctx.emit({kind="ev1_err", pair=pr[1], err=tostring(errp)}) end
end
-- repeated additions with ONE player (the first run reused its player)
do
  local recipe = sm:getEvolvedRecipe("FruitSalad")
  local p = newp()
  local out = {}
  for k = 1, 12 do
    local base, used = instanceItem(tostring(recipe:getBaseItem())), instanceItem("Base.BerryGeneric4")
    local h0 = sig(base)
    local ok, ret = pcall(function() return recipe:addItem(base, used, p) end)
    out[#out + 1] = (math.abs(sig(base) - h0) > 1e-9 or (ok and ret ~= nil)) and 1 or 0
  end
  ctx.emit({kind="ev1_reuse", seq=out})
end
-- how often a wild food is poisonous when made
do
  local tally = {}
  for _, n in ipairs({"BerryGeneric1", "BerryGeneric2", "BerryGeneric3", "BerryGeneric4", "BerryGeneric5", "BerryPoisonIvy", "MushroomGeneric1", "MushroomGeneric2", "MushroomGeneric3", "MushroomGeneric4", "MushroomGeneric5", "MushroomGeneric6", "MushroomGeneric7", "Millipede", "MonarchCaterpillar"}) do
    local t = {}
    for k = 1, 600 do local it = instanceItem("Base." .. n); local pw = it:getPoisonPower(); t[tostring(pw)] = (t[tostring(pw)] or 0) + 1 end
    tally[n] = t
  end
  ctx.emit({kind="wild_power", tally=tally})
end
ctx.emit({kind="ev1_done"})
