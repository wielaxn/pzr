local emit = ...
local it = getScriptManager():getItem("OX2.Order")
local b = it:getLoadedScriptBodies()
for i = 0, b:size() - 1, 2 do emit(tostring(b:get(i)) .. " " .. string.gsub(string.gsub(tostring(b:get(i+1)), "%s+", " "), "^ ", "")) end
emit("file " .. tostring(PzrItemsDump.propMap(it).getFileName))
