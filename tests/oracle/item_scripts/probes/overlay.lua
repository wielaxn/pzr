local emit = ...
local sm = getScriptManager()
for _, f in ipairs({ "OX.Shared", "OX.OnlyA", "OX.OnlyB", "OX.AfterHazardA", "Base.Axe" }) do
  local it = sm:getItem(f)
  if it then
    local m = PzrItemsDump.propMap(it)
    local b = it:getLoadedScriptBodies()
    local src = {}
    for i = 0, b:size() - 1, 2 do src[#src+1] = tostring(b:get(i)) end
    emit(f .. " w=" .. tostring(m.getActualWeight) .. " icon=" .. tostring(m.getIcon) .. " tip=" .. tostring(m.getTooltip) .. " modid=" .. tostring(m.getModID) .. " bodies=" .. table.concat(src, ",") .. " file=" .. tostring(m.getFileName))
  else emit(f .. " absent") end
end
local mods = getActivatedMods and getActivatedMods() or nil
if mods then local t = {} for i = 0, mods:size() - 1 do t[#t+1] = tostring(mods:get(i)) end emit("activated: " .. table.concat(t, ",")) end
