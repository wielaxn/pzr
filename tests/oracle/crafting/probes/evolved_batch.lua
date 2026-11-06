-- Evolved recipe sample runner (spec/sim/crafting.md, part E). Input pzr_evolved_list.txt: one line per case `recipe<TAB>item1,item2,...`
-- (short item names as the recipe's own list holds them). For each recipe: (a) each item added alone to a fresh base item, (b) all items added in
-- order to one base item. One `evo` line per addition records the base item's values before and after.
local ctx = ...
local sm = getScriptManager()
local p0 = ctx.player()

local function newPlayer() return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0) end
local FOOD = { "getHungerChange", "getThirstChange", "getCalories", "getCarbohydrates", "getLipids", "getProteins", "getUnhappyChange", "getBoredomChange",
  "getStressChange", "getEnduranceChange", "getPoisonPower", "getAge", "getOffAge", "getOffAgeMax", "getActualWeight", "getBaseHunger", "getHungChange",
  "getPoisonDetectionLevel", "getUseForPoison", "getPoisonLevelForRecipe", "getFatigueChange", "getAlcoholPower", "getReduceInfectionPower", "getCookingTime", "getMinutesToCook", "getMinutesToBurn" }
local FLAGS = { "isCooked", "isBurnt", "isRotten", "isFrozen", "isSpice", "isbDangerousUncooked", "isCookable", "isIsCookable", "isPackaged", "isFresh", "isTainted" }
local function foodState(it)
  local s = { t = it:getFullType() }
  for _, g in ipairs(FOOD) do local ok, v = pcall(function() return it[g](it) end) if ok and v ~= nil and type(v) ~= "userdata" then s[g] = v end end
  for _, g in ipairs(FLAGS) do local ok, v = pcall(function() return it[g](it) end) if ok and v ~= nil and type(v) == "boolean" then s[g] = v end end
  pcall(function() s.name = it:getName() end)
  pcall(function() s.display = it:getDisplayName() end)
  pcall(function() local l = it:getExtraItems() if l then local t = {} for i = 0, l:size() - 1 do t[#t + 1] = l:get(i) end s.extra = t end end)
  pcall(function() local l = it:getSpices() if l then local t = {} for i = 0, l:size() - 1 do t[#t + 1] = l:get(i) end s.spices = t end end)
  pcall(function() s.hasEvolved = it:getEvolvedRecipeName() end)
  return s
end
local function same(a, b)
  for k, v in pairs(a) do if b[k] ~= v and type(v) ~= "table" then return false end end
  return true
end

local function make(full)
  return instanceItem(full)
end

local function addOne(recipe, base, used, p, rec)
  rec.before = foodState(base)
  rec.used_state = foodState(used)
  local ok, res = pcall(function() return recipe:addItem(base, used, p) end)
  rec.ok = ok
  if not ok then rec.err = tostring(res) else rec.ret = res and tostring(res) or nil end
  rec.after = foodState(base)
  pcall(function() if res and res ~= base and res.getFullType then rec.ret_state = foodState(res) end end)
  return ok, res
end

local lines = ctx.read_lines("pzr_evolved_list.txt")
local last_yield = ctx.ms()
for _, line in ipairs(lines) do
  local rname, items = string.match(line, "^([^\t]+)\t(.*)$")
  if rname then
    local recipe = sm:getEvolvedRecipe(rname)
    local p = newPlayer()
    if recipe == nil then ctx.emit({ kind = "evo", recipe = rname, err = "no recipe" })
    else
      local list = {}
      for it in string.gmatch(items, "[^,]+") do list[#list + 1] = it end
      local baseFull = recipe:getBaseItem()
      local baseType = tostring(baseFull)
      -- (a) alone
      for i, short in ipairs(list) do
        local rec = { kind = "evo", mode = "alone", recipe = rname, base = baseType, item = short, index = i }
        local ok = pcall(function()
          local entry = recipe:getItemsList():get(short)
          rec.uses = entry and entry:getUse() or nil
          local usedFull = entry and entry:getFullType() or ("Base." .. short)
          rec.used = usedFull
          local base = make(baseType)
          local used = make(usedFull)
          addOne(recipe, base, used, p, rec)
          pcall(function() rec.used_after = foodState(used) end)
        end)
        if not ok then rec.fatal = true end
        ctx.emit(rec)
      end
      -- (b) chain
      local base = make(baseType)
      for i, short in ipairs(list) do
        local rec = { kind = "evo", mode = "chain", recipe = rname, base = baseType, item = short, index = i }
        pcall(function()
          local entry = recipe:getItemsList():get(short)
          local usedFull = entry and entry:getFullType() or ("Base." .. short)
          rec.used = usedFull
          local used = make(usedFull)
          addOne(recipe, base, used, p, rec)
        end)
        ctx.emit(rec)
      end
    end
    if ctx.ms() - last_yield > 400 then ctx.tick(1) last_yield = ctx.ms() end
  end
end
ctx.emit({ kind = "batch_end", n = #lines })
