-- S1 probe 7: what the creation hooks of every item script that names one draw and set (spec/sim/item-oncreate.md).
-- For each item whose script has a creation hook function (ItemCodeOnCreate.* and Fishing.*), makes the item many times and emits ONE line:
--   {tag = "hook.draw", item, hook, n, f = {field = {value = count}}, num = {field = {n, min, max, mean}}}
-- Fields (as text): name, display (the script's display name, before any hook renames the item), date (year-month of a magazine's title key), custom_name, the mod data keys (a table value is flattened: printMedia.title), texture, colour, custom_colour,
-- calories, lipids, carbohydrates, proteins, hung_change, actual_weight (numbers: n, min, max, mean, sd), used_delta, learned (the learned recipes, sorted), learned_count, locked_by, model_index, world_model, static_model, tooltip, pages,
-- fluid (the primary fluid and the container colour), world_scale, base_hunger, weight. A mod data value ending in `_<digits>` (the photos'
-- random number) is counted without the digits; the digits go to `num`.
-- Server script; receives ctx. Run: python3 tools/oracle/sim.py --script tests/oracle/items/s1_item_oncreate.lua --id s1_oncreate --bot --fast-stop
-- Optional second run for the dates: add --sandbox StartYear=3 and --id s1_oncreate_year3 (the five date hooks read the sandbox start year).
local ctx = ...
local function g(o, m, ...)
  if o == nil or o == "nil" or o == "err" then return "err" end
  local okf, fn = pcall(function() return o[m] end)
  if not okf or fn == nil then return "err" end
  local ok, v = pcall(fn, o, ...)
  if ok then return v == nil and "nil" or v end
  return "err"
end

local DEFAULT_SAMPLES = 200
-- Hooks that draw from a long table: many more samples so each entry is seen about 5 to 20 times.
local MANY = 3000
local SAMPLES_BY_HOOK = {
  ["ItemCodeOnCreate.onCreateBrochure"] = MANY, ["ItemCodeOnCreate.onCreateFlier"] = MANY, ["ItemCodeOnCreate.onCreatePhoto"] = MANY,
  ["ItemCodeOnCreate.onCreateSecretPhoto"] = MANY, ["ItemCodeOnCreate.onCreateRacyPhoto"] = MANY, ["ItemCodeOnCreate.onCreateVeryOldPhoto"] = MANY,
  ["ItemCodeOnCreate.onCreatePostcard"] = MANY, ["ItemCodeOnCreate.onCreateSnowGlobe"] = MANY, ["ItemCodeOnCreate.onCreateDogTagPet"] = MANY,
  ["ItemCodeOnCreate.onCreateComicBook"] = MANY, ["ItemCodeOnCreate.onCreateComicBookRetail"] = MANY, ["ItemCodeOnCreate.onCreateBusinessCard"] = MANY,
  ["ItemCodeOnCreate.onCreateCatalogue"] = MANY, ["ItemCodeOnCreate.onCreateRpgManual"] = MANY, ["ItemCodeOnCreate.onCreateLocket"] = MANY,
  ["ItemCodeOnCreate.onCreateDoodle"] = MANY, ["ItemCodeOnCreate.onCreateDoodleKids"] = MANY, ["ItemCodeOnCreate.onCreateStockCertificate"] = MANY,
  ["ItemCodeOnCreate.onCreateGenericMail"] = MANY, ["ItemCodeOnCreate.onCreateLetterHandwritten"] = MANY, ["ItemCodeOnCreate.onCreateOldNewspaper"] = MANY,
  ["ItemCodeOnCreate.onCreateRecentNewspaper"] = MANY, ["ItemCodeOnCreate.onCreateRandomColor"] = MANY, ["ItemCodeOnCreate.onCreateHottieZ"] = MANY,
  ["ItemCodeOnCreate.onCreateIDCard"] = MANY, ["ItemCodeOnCreate.onCreateIDCardMale"] = MANY, ["ItemCodeOnCreate.onCreateIDCardFemale"] = MANY,
  ["ItemCodeOnCreate.onCreateMonogram"] = 1000, ["ItemCodeOnCreate.scratchTicketWinner"] = MANY, ["ItemCodeOnCreate.onCreateGasMask"] = 1000,
  ["ItemCodeOnCreate.onCreateLipstick"] = 1000, ["ItemCodeOnCreate.onCreateFabricRoll"] = 1000, ["ItemCodeOnCreate.onCreateSprayPaint"] = 1000,
  ["ItemCodeOnCreate.onCreateToyPlane"] = 1000, ["ItemCodeOnCreate.onCreatePaperwork"] = 1000, ["ItemCodeOnCreate.onCreateTVMagazine"] = 1000,
  ["ItemCodeOnCreate.onCreateRecipeClipping"] = 1000,
}
-- The subject books (122 items) and subject magazines (50 items) take the default; the plain Magazine and the schematics take more.
local SAMPLES_BY_ITEM = {["Base.Magazine"] = MANY, ["Base.ExplosiveSchematic"] = 1000, ["Base.MeleeWeaponSchematic"] = 1000, ["Base.BSToolsSchematic"] = 1000,
  ["Base.ArmorSchematic"] = 1000, ["Base.CookwareSchematic"] = 1000, ["Base.SurvivalSchematic"] = 1000, ["Base.SewingPattern"] = 1000}

local function sorted_keys(t)
  local keys = {}
  for k in pairs(t) do keys[#keys + 1] = tostring(k) end
  table.sort(keys)
  return keys
end

local function bump(f, field, value)
  f[field] = f[field] or {}
  value = tostring(value)
  f[field][value] = (f[field][value] or 0) + 1
end

local function bump_num(num, field, value)
  local s = num[field]
  if not s then s = {n = 0, min = value, max = value, sum = 0, sum2 = 0} num[field] = s end
  s.n = s.n + 1
  s.sum = s.sum + value
  s.sum2 = s.sum2 + value * value
  if value < s.min then s.min = value end
  if value > s.max then s.max = value end
end

local function strip_number(f, num, field, text)
  local month, year = string.match(text, "_(%d+)_(%d%d%d%d)$")
  if month then bump(f, "date", year .. "-" .. string.format("%02d", tonumber(month))) end
  local head, digits = string.match(text, "^(.*_)(%d+)$")
  if head then
    bump(f, field, head .. "#")
    bump_num(num, field, tonumber(digits))
  else
    bump(f, field, text)
  end
end

local function walk_mod_data(f, num, prefix, tbl)
  for _, key in ipairs(sorted_keys(tbl)) do
    local value = tbl[key]
    if type(value) == "table" then walk_mod_data(f, num, prefix .. key .. ".", value)
    else strip_number(f, num, "md:" .. prefix .. key, tostring(value)) end
  end
end

local function round3(v) if type(v) ~= "number" then return tostring(v) end return string.format("%.3f", v) end

local function recipes_of(it)
  local list = g(it, "getLearnedRecipes")
  if list == "nil" or list == "err" then return nil end
  local t = {}
  for i = 0, list:size() - 1 do t[#t + 1] = tostring(list:get(i)) end
  table.sort(t)
  return t
end

local function fluid_text(it)
  local fc = g(it, "getFluidContainer")
  if fc == "nil" or fc == "err" then return nil end
  local primary = g(fc, "getPrimaryFluid")
  local name = (primary ~= "nil" and primary ~= "err") and tostring(g(primary, "getFluidTypeString")) or "-"
  local color = g(fc, "getColor")
  local c = (color ~= "nil" and color ~= "err") and (round3(color:getR()) .. "," .. round3(color:getG()) .. "," .. round3(color:getB())) or "-"
  return name .. "/" .. c
end

local function display_of(it)
  local script = g(getScriptManager(), "FindItem", it:getFullType())
  if script == "nil" or script == "err" then return "err" end
  return g(script, "getDisplayName")
end

local function observe(it, f, num)
  bump(f, "name", g(it, "getName"))
  bump(f, "display", display_of(it))
  bump(f, "custom_name", g(it, "isCustomName"))
  walk_mod_data(f, num, "", it:getModData())
  local tex = g(it, "getTexture")
  bump(f, "texture", (tex ~= "nil" and tex ~= "err") and tostring(g(tex, "getName")) or tostring(tex))
  bump(f, "colour", round3(g(it, "getColorRed")) .. "," .. round3(g(it, "getColorGreen")) .. "," .. round3(g(it, "getColorBlue")))
  bump(f, "custom_colour", g(it, "isCustomColor"))
  bump(f, "used_delta", round3(g(it, "getUsedDelta")))
  local recipes = recipes_of(it)
  if recipes then bump(f, "learned", table.concat(recipes, ";")) bump(f, "learned_count", #recipes) end
  bump(f, "locked_by", "len" .. string.len(tostring(g(it, "getLockedBy"))))
  local locked = tonumber(g(it, "getLockedBy"))
  if locked then bump_num(num, "locked_by", locked) end
  bump(f, "model_index", g(it, "getModelIndex"))
  bump(f, "world_model", g(it, "getWorldStaticModel"))
  bump(f, "static_model", g(it, "getStaticModel"))
  bump(f, "tooltip", g(it, "getTooltip"))
  bump(f, "pages", g(it, "getNumberOfPages"))
  local fluid = fluid_text(it)
  if fluid then bump(f, "fluid", fluid) end
  bump(f, "world_scale", round3(g(it, "getWorldScale")))
  bump(f, "weight", round3(g(it, "getActualWeight")))
  bump(f, "base_hunger", round3(g(it, "getBaseHunger")))
  for field, getter in pairs({calories = "getCalories", lipids = "getLipids", carbohydrates = "getCarbohydrates", proteins = "getProteins", hung_change = "getHungChange",
                              actual_weight = "getActualWeight"}) do
    local v = g(it, getter)
    if type(v) == "number" then bump_num(num, field, v) end
  end
end

local function sample(full, hook, n)
  local f, num, made = {}, {}, 0
  for i = 1, n do
    local ok, it = pcall(instanceItem, full)
    if ok and it then
      made = made + 1
      observe(it, f, num)
    end
  end
  local numbers = {}
  for field, s in pairs(num) do
    local mean = s.sum / s.n
    local variance = math.max(0, s.sum2 / s.n - mean * mean)
    numbers[field] = {n = s.n, min = s.min, max = s.max, mean = mean, sd = math.sqrt(variance)}
  end
  ctx.emit({tag = "hook.draw", item = full, hook = hook, n = made, f = f, num = numbers})
end

local all = getScriptManager():getAllItems()
local todo = {}
for i = 0, all:size() - 1 do
  local script = all:get(i)
  local hook = g(script, "getLuaCreate")
  if hook ~= "nil" and hook ~= "err" and hook ~= nil and hook ~= "" then todo[#todo + 1] = {full = script:getFullName(), hook = tostring(hook)} end
end
table.sort(todo, function(a, b) return a.full < b.full end)
ctx.emit({tag = "hook.list", count = #todo})
for _, entry in ipairs(todo) do
  local n = SAMPLES_BY_ITEM[entry.full] or SAMPLES_BY_HOOK[entry.hook] or DEFAULT_SAMPLES
  local ok, err = pcall(sample, entry.full, entry.hook, n)
  if not ok then ctx.emit({tag = "section_error", item = entry.full, err = tostring(err):sub(1, 160)}) end
  ctx.tick(1)
end

-- The slicing test the fish hook calls: true when the fish weighs more than 0.6 (rows hook.cutfish: the answer at four stored weights).
do
  local ok, err = pcall(function()
    for _, weight in ipairs({0.5, 0.6, 0.61, 0.7}) do
      local fish = instanceItem("Base.BlackCrappie")
      fish:setActualWeight(weight)
      fish:setCustomWeight(true)
      ctx.emit({tag = "hook.cutfish", weight = weight, actual = tostring(fish:getActualWeight()), answer = tostring(RecipeCodeOnTest.cutFish(fish, nil))})
    end
  end)
  if not ok then ctx.emit({tag = "section_error", item = "cutfish", err = tostring(err):sub(1, 160)}) end
end
