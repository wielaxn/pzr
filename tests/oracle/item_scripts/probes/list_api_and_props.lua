local emit = ...
local sm = getScriptManager()
local mt = getmetatable(sm)
local names = {}
for k, v in pairs(mt.__index) do names[#names+1] = tostring(k) end
table.sort(names)
local keep = {}
for _, n in ipairs(names) do if string.find(n:lower(), "item") then keep[#keep+1] = n end end
emit("ScriptManager item-related: " .. table.concat(keep, " "))
PREFIX = "T9"
local all = sm:getAllItems()
local base = PzrItemsDump.propMap(sm:getItem("T9.Empty"))
for i = 0, all:size() - 1 do
  local it = all:get(i)
  if it:getModuleName() == "T9" then
    local m = PzrItemsDump.propMap(it)
    local parts = {}
    for k, v in pairs(m) do if base[k] ~= v and k ~= "getRegistry_id" and k ~= "getScriptVersion" and k ~= "getLoadedScriptBodyCount" then parts[#parts+1] = k .. "=" .. v end end
    table.sort(parts)
    emit(it:getFullName() .. " :: " .. table.concat(parts, " "))
  end
end
