-- Follow-up 3: (1) which read of an ingredient made the first run's six additions fail; (2) at which step of a performed recipe the real player's experience arrives.
local ctx = ...
local sm = getScriptManager()
local p0 = ctx.player()
local function newPlayer() return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0) end
local GETTERS = { "getHungerChange", "getThirstChange", "getCalories", "getCarbohydrates", "getLipids", "getProteins", "getUnhappyChange", "getBoredomChange",
  "getStressChange", "getEnduranceChange", "getPoisonPower", "getAge", "getOffAge", "getOffAgeMax", "getActualWeight", "getBaseHunger", "getHungChange",
  "getPoisonDetectionLevel", "getUseForPoison", "getPoisonLevelForRecipe", "getFatigueChange", "getAlcoholPower", "getReduceInfectionPower", "getCookingTime",
  "getMinutesToCook", "getMinutesToBurn", "isCooked", "isBurnt", "isRotten", "isFrozen", "isSpice", "isbDangerousUncooked", "isCookable", "isIsCookable",
  "isPackaged", "isFresh", "isTainted", "getName", "getDisplayName", "getExtraItems", "getSpices", "getEvolvedRecipeName" }
local function tryAdd(rname, usedFull, getter)
  local recipe = sm:getEvolvedRecipe(rname)
  local p = newPlayer()
  local base, used = instanceItem(tostring(recipe:getBaseItem())), instanceItem(usedFull)
  if getter then pcall(function() return used[getter](used) end) end
  local ok, res = pcall(function() return recipe:addItem(base, used, p) end)
  return ok and res ~= nil
end
for _, pair in ipairs({ { "FruitSalad", "Base.BerryGeneric4" }, { "Stir fry", "Base.MushroomGeneric2" } }) do
  local row = { kind = "g3", pair = pair[1] .. "+" .. pair[2], plain = tryAdd(pair[1], pair[2], nil), refusing = {} }
  for _, g in ipairs(GETTERS) do if not tryAdd(pair[1], pair[2], g) then row.refusing[#row.refusing + 1] = g end end
  -- all getters in the first run's order
  local recipe = sm:getEvolvedRecipe(pair[1])
  local p = newPlayer()
  local base, used = instanceItem(tostring(recipe:getBaseItem())), instanceItem(pair[2])
  for _, g in ipairs(GETTERS) do pcall(function() return used[g](used) end) end
  local ok, res = pcall(function() return recipe:addItem(base, used, p) end)
  row.after_all_getters = ok and res ~= nil
  ctx.emit(row)
end
-- experience stage by stage
local function xpOf(pl, perk) return pl:getXp():getXP(perk) end
local real = p0
local recipe = sm:getCraftRecipe("SawLogs")
local inv = real:getInventory()
inv:AddItem("Base.Log") inv:AddItem("Base.Saw")
local conts = ArrayList.new() conts:add(inv)
local logic = HandcraftLogic.new(real, nil, nil)
logic:setContainers(conts) logic:setRecipe(recipe) logic:autoPopulateInputs()
local w0 = xpOf(real, Perks.Woodwork)
local ok1, perf = pcall(function() return logic:performCurrentRecipe() end)
local w1 = xpOf(real, Perks.Woodwork)
pcall(function() logic:getRecipeData():luaCallOnCreate(real) end)
local w2 = xpOf(real, Perks.Woodwork)
pcall(function() logic:getRecipeData():processDestroyAndUsedItems(real) end)
local w3 = xpOf(real, Perks.Woodwork)
ctx.emit({ kind = "xp3", performed = ok1 and perf, after_perform = w1 - w0, after_create = w2 - w1, after_process = w3 - w2 })
-- the same with a scenario player that is added to the world's player list? (not tried) ; with the real player at another level
real:setPerkLevelDebug(Perks.Woodwork, 5)
local a0 = xpOf(real, Perks.Woodwork)
pcall(function() recipe:addXP(real) end)
ctx.emit({ kind = "xp3", step = "addXP at Woodwork 5", gain = xpOf(real, Perks.Woodwork) - a0 })
real:getXp():setXPToLevel(Perks.Woodwork, 0)
-- the real player's boost map
pcall(function() ctx.emit({ kind = "xp3", step = "boost map", v = tostring(real:getDescriptor():getXPBoostMap()) }) end)
ctx.emit({ kind = "batch_end" })
