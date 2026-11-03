-- list items whose body count > 1 in MODS or named in WATCH; print body sources and flattened text
local emit = ...
local sm = getScriptManager()
local all = sm:getAllItems()
local function flat(s) return (string.gsub(string.gsub(s, "%s+", " "), "^ ", "")) end
local list = {}
for i = 0, all:size() - 1 do
  local it = all:get(i)
  if (MODS[it:getModuleName()] or WATCH[it:getFullName()]) then list[#list+1] = it end
end
table.sort(list, function(a, b) return a:getFullName() < b:getFullName() end)
for _, it in ipairs(list) do
  local b = it:getLoadedScriptBodies()
  local parts = {}
  for i = 0, b:size() - 1, 2 do parts[#parts+1] = tostring(b:get(i)) .. "{" .. flat(tostring(b:get(i+1))) .. "}" end
  local m = PzrItemsDump.propMap(it)
  emit(it:getFullName() .. " id=" .. tostring(m.getRegistry_id) .. " file=" .. tostring(m.getFileName) .. " w=" .. tostring(m.getActualWeight) .. " icon=" .. tostring(m.getIcon) .. " bodies: " .. table.concat(parts, " ++ "))
end
