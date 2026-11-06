-- ev3: poisonous wild foods are fixed per world; does the evolved recipe refuse them, and by what (foraging level, detection level)?
local sm = getScriptManager()
local sqf = freeSquare(true)
local function newp() return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), sqf:getX() + 0.5, sqf:getY() + 0.5, 0) end
local function sig(b)
  local h = 0
  pcall(function() h = b:getHungerChange() end)
  local n = 0
  pcall(function() n = b:getExtraItems():size() end)
  return h * 1000 + n
end
local WILD = {"BerryGeneric1", "BerryGeneric2", "BerryGeneric3", "BerryGeneric4", "BerryGeneric5", "BerryPoisonIvy", "MushroomGeneric1", "MushroomGeneric2", "MushroomGeneric3", "MushroomGeneric4", "MushroomGeneric5", "MushroomGeneric6", "MushroomGeneric7"}
local info = {}
for _, n in ipairs(WILD) do
  local it = instanceItem("Base." .. n)
  local det = -9
  pcall(function() det = it:getPoisonDetectionLevel() end)
  local tally = {}
  for k = 1, 100 do local pw = instanceItem("Base." .. n):getPoisonPower(); tally[tostring(pw)] = (tally[tostring(pw)] or 0) + 1 end
  info[#info + 1] = {name = n, power = it:getPoisonPower(), det = det, tally = tally}
end
ctx.emit({kind = "ev3_wild", info = info})
local PAIRS = {}
for _, w in ipairs(info) do
  local berry = w.name:find("Berry") ~= nil
  if berry then PAIRS[#PAIRS + 1] = {"FruitSalad", w.name}; PAIRS[#PAIRS + 1] = {"Oatmeal", w.name}
  else PAIRS[#PAIRS + 1] = {"Roasted Vegetables", w.name}; PAIRS[#PAIRS + 1] = {"Stir fry", w.name} end
end
for _, pr in ipairs(PAIRS) do
 local okp, errp = pcall(function()
  local recipe = sm:getEvolvedRecipe(pr[1])
  local baseFull = tostring(recipe:getBaseItem())
  local rows = {}
  for k = 0, 10 do
    local p = newp()
    pcall(function() p:setPerkLevelDebug(Perks.PlantScavenging, k) end)
    local base, used = instanceItem(baseFull), instanceItem("Base." .. pr[2])
    local power = used:getPoisonPower()
    local h0 = sig(base)
    local ok, ret = pcall(function() return recipe:addItem(base, used, p) end)
    local changed = math.abs(sig(base) - h0) > 1e-9 or (ok and ret ~= nil)
    local pw_after = -1
    pcall(function() pw_after = base:getPoisonPower() end)
    rows[#rows + 1] = {forage = k, changed = changed, power = power, base_power = pw_after}
  end
  ctx.emit({kind = "ev3", recipe = pr[1], ingredient = pr[2], rows = rows})
 end)
 if not okp then ctx.emit({kind = "ev3_err", pair = pr[1], err = tostring(errp)}) end
end
ctx.emit({kind = "ev3_done"})
