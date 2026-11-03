local emit = ...
local sm = getScriptManager()
for _, f in ipairs({ "T3.Twice", "T3.OrderTest", "Base.Axe" }) do
  local m = PzrItemsDump.propMap(sm:getItem(f))
  emit(f .. " tip=" .. tostring(m.getTooltip) .. " w=" .. tostring(m.getActualWeight) .. " maxdmg=" .. tostring(m.getMaxDamage) .. " icon=" .. tostring(m.getIcon) .. " type=" .. tostring(m.getItemType) .. " tags=" .. tostring(m.getTags) .. " bodycount=" .. tostring(m.getLoadedScriptBodyCount) .. " file=" .. tostring(m.getFileName) .. " dispcat=" .. tostring(m.getDisplayCategory))
  local lines = sm:getItem(f):getScriptLines()
  local t = {}
  for i = 0, lines:size() - 1 do t[#t+1] = string.gsub(tostring(lines:get(i)), "%s+", " ") end
  emit("   scriptlines " .. #t .. ": " .. string.sub(table.concat(t, " | "), 1, 400))
end
emit("case lookups: " .. tostring(sm:getItem("t3.twice")) .. " / " .. tostring(sm:getItem("T3.twice")) .. " / " .. tostring(sm:getItem("base.axe")) .. " / " .. tostring(sm:getItem("Axe")) .. " / " .. tostring(sm:getItem("Base.axe")))
