-- After a mod with a sandbox-options.txt loaded: dump the options whose name starts with Zz (plus the count).
local emit = ...
local so = getSandboxOptions()
local function call(o, m, ...) local ok, r = pcall(function(...) return o[m](o, ...) end, ...) if ok then return r end return nil end
local function s(v) if v == nil then return "<nil>" end return (tostring(v):gsub("[\t\r\n]", " ")) end
emit("COUNT\t" .. so:getNumOptions())
for i = 0, so:getNumOptions() - 1 do
  local o = so:getOptionByIndex(i)
  local name = o:getName()
  if name:sub(1, 2) == "Zz" or call(o, "isCustom") then
    local f = {"S", i, name, s(call(o, "getType")), s(call(o, "getTableName")), s(call(o, "getShortName")),
      s(call(o, "getValue")), s(call(o, "getDefaultValue")), s(call(o, "getMin")), s(call(o, "getMax")),
      s(call(o, "getNumValues")), s(call(o, "getPageName")), s(call(o, "isCustom")), s(call(o, "getTranslatedName")),
      s(call(o, "getTooltip")), s(call(o, "getValueTranslation"))}
    emit(table.concat(f, "\t"))
    local v = SandboxVars
    local t, sn = call(o, "getTableName"), call(o, "getShortName")
    if t then v = SandboxVars and SandboxVars[t] end
    emit("T\t" .. name .. "\t" .. type(v and v[sn]) .. "\t" .. s(v and v[sn]))
  end
end
local pages = {}
if ServerSettingsScreen and ServerSettingsScreen.getSandboxSettingsTable then
  local ok, t = pcall(ServerSettingsScreen.getSandboxSettingsTable)
  if ok then
    for _, page in ipairs(t) do
      local names = {}
      for _, st in ipairs(page.settings) do
        if st.name:sub(1, 2) == "Zz" then names[#names+1] = st.name end
      end
      if #names > 0 then emit("G\t" .. s(page.name) .. "\t" .. table.concat(names, ",")) end
    end
  end
end
emit("done")
