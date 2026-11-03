-- prints, per item of module MODS (table of module names), the props that differ from the baseline item BASE
local emit = ...
local sm = getScriptManager()
local all = sm:getAllItems()
local base = PzrItemsDump.propMap(sm:getItem(BASE))
local list = {}
for i = 0, all:size() - 1 do
  local it = all:get(i)
  if MODS[it:getModuleName()] then list[#list+1] = it end
end
table.sort(list, function(a, b) return a:getFullName() < b:getFullName() end)
emit("found " .. #list)
local IGN = { getFullName=1, getName=1, getScriptObjectFullType=1, getScriptObjectName=1, getDisplayName=1, getRegistry_id=1, getScriptVersion=1, getFileAbsPath=1, getFileName=1, getLoadedScriptBodyCount=1, getModID=1, getUsedInRecipes=1, getResearchableRecipes=1, getLearnedRecipes=1 }
for _, it in ipairs(list) do
  local m = PzrItemsDump.propMap(it)
  local parts = {}
  for k, v in pairs(m) do if not IGN[k] and base[k] ~= v then parts[#parts+1] = k .. "=" .. v end end
  for k, v in pairs(base) do if m[k] == nil and not IGN[k] then parts[#parts+1] = k .. "=<absent>" end end
  table.sort(parts)
  emit(it:getFullName() .. " :: " .. table.concat(parts, " "))
end
