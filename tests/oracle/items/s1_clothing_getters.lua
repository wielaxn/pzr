-- S1 probe 9: what the getters of a piece of clothing answer, for every clothing item of the build: the numbers and texts of the script
-- (defenses, insulation, speed modifiers, the body location, the covered parts, the blood locations), and whether each call answers.
-- The inventory's item menu and the worn-clothing tooltips read these. One row per item; each value is the call's answer as text, `nil`, or `err`.
-- Server script (tools/oracle/sim.py --script tests/oracle/items/s1_clothing_getters.lua --id s1_clothing_getters --bot); receives ctx.
-- The same file must run on our host with the same lines (tests/oracle/items/check_s1.py --probe s1_clothing_getters compares them).
local ctx = ...
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function listtext(l)
  if l == nil then return "nil" end
  local ok, text = pcall(function()
    local out = {}
    for i = 0, l:size() - 1 do out[#out + 1] = tostring(l:get(i)) end
    return l:size() .. ":" .. table.concat(out, ",")
  end)
  return ok and text or "err"
end
local NUMBERS = {"getBiteDefense", "getScratchDefense", "getBulletDefense", "getNeckProtectionModifier", "getInsulation", "getWindresistance",
  "getWaterResistance", "getRunSpeedModifier", "getCombatSpeedModifier", "getStompPower", "getDiscomfortModifier", "getHolesNumber",
  "getPatchesNumber", "getBloodlevel", "getBloodLevel", "getWetness", "getCondition", "getConditionMax", "getChanceToFall", "getTemperature",
  "getConditionLowerChance", "getWeight", "getActualWeight", "getBloodLevelAdjustedLow", "getBloodLevelAdjustedHigh",
  "getClothingDirtynessIncreaseLevel", "getDirtyness"}
local TEXTS = {"getClothingExtraSubmenu", "getBodyLocation", "getFabricType", "getCategory", "getDisplayCategory", "getType", "getFullType",
  "getAttachmentType", "getTooltip", "getBreakSound", "getEquipSound", "getUnequipSound"}
local FLAGS = {"canBe3DRender", "getCanHaveHoles", "canBeEquipped", "isCosmetic", "IsClothing", "IsFood", "IsWeapon", "IsInventoryContainer",
  "isWet", "isEquipped", "isWorn", "isBroken", "isTwoHandWeapon", "isRequiresEquippedBothHands", "canBeActivated"}
local LISTS = {"getBloodClothingType", "getClothingItemExtra", "getClothingItemExtraOption"}

local function call(o, m) local ok, v = pcall(function() return o[m](o) end) if ok then return v end return "err" end

local all = getScriptManager():getAllItems()
local names = {}
for i = 0, all:size() - 1 do names[#names + 1] = all:get(i):getFullName() end
table.sort(names)
for _, full in ipairs(names) do
  local ok, item = pcall(function() return instanceItem(full) end)
  if ok and item and instanceof(item, "Clothing") then
    local row = {tag = "clo.getters", item = full}
    local numbers, texts, flags, lists = {}, {}, {}, {}
    for _, m in ipairs(NUMBERS) do local v = call(item, m) numbers[#numbers + 1] = m:gsub("^get", "") .. "=" .. (type(v) == "number" and string.format("%.4f", v) or S(v)) end
    for _, m in ipairs(TEXTS) do texts[#texts + 1] = m:gsub("^get", "") .. "=" .. S(call(item, m)) end
    for _, m in ipairs(FLAGS) do flags[#flags + 1] = m .. "=" .. S(call(item, m)) end
    for _, m in ipairs(LISTS) do lists[#lists + 1] = m:gsub("^get", "") .. "=" .. listtext(call(item, m)) end
    row.numbers = table.concat(numbers, " ")
    row.texts = table.concat(texts, " | ")
    row.flags = table.concat(flags, " ")
    row.lists = table.concat(lists, " ; ")
    ctx.emit(row)
    ctx.emit({tag = "clo.covered", item = full, parts = listtext(call(item, "getCoveredParts"))})
  end
end
