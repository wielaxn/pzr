-- Dump every sandbox option the game defines and what Lua sees of them.
-- Lines (text, tab separated): COUNT, S (option), V (enum value text), T (SandboxVars view), X (extra keys of the
-- SandboxVars table), M (method names), D (derived values), done.
local emit = ...
local so = getSandboxOptions()
local n = so:getNumOptions()
emit("COUNT\t" .. tostring(n))
local function call(o, m, ...)
  local ok, r = pcall(function(...) return o[m](o, ...) end, ...)
  if ok then return r end
  return nil
end
local function s(v)
  if v == nil then return "<nil>" end
  return (tostring(v):gsub("[\t\r\n]", " "))
end
local known = {}
for i = 0, n - 1 do
  local o = so:getOptionByIndex(i)
  local f = {"S", i}
  local ty = call(o, "getType")
  f[#f+1] = s(call(o, "getName"))
  f[#f+1] = s(ty)
  f[#f+1] = s(call(o, "getTableName"))
  f[#f+1] = s(call(o, "getShortName"))
  f[#f+1] = s(call(o, "getValue"))
  f[#f+1] = s(call(o, "getDefaultValue"))
  f[#f+1] = s(call(o, "getMin"))
  f[#f+1] = s(call(o, "getMax"))
  f[#f+1] = s(call(o, "getNumValues"))
  f[#f+1] = s(call(o, "getPageName"))
  f[#f+1] = s(call(o, "isCustom"))
  f[#f+1] = s(call(o, "getTranslatedName"))
  f[#f+1] = s(call(o, "getTooltip"))
  f[#f+1] = s(call(o, "getValueTranslation"))
  f[#f+1] = s(call(o, "getValueAsString"))
  f[#f+1] = s(call(o, "getValueAsLuaString"))
  emit(table.concat(f, "\t"))
  if ty == "enum" then
    local nv = call(o, "getNumValues")
    for k = 1, nv do
      emit("V\t" .. s(call(o, "getName")) .. "\t" .. k .. "\t" .. s(call(o, "getValueTranslationByIndexOrNull", k)))
    end
  end
  -- what the global SandboxVars table holds for this option
  local tn, sn = call(o, "getTableName"), call(o, "getShortName")
  local holder = SandboxVars
  if tn ~= nil then holder = SandboxVars and SandboxVars[tn] end
  local v = holder and holder[sn]
  emit("T\t" .. s(call(o, "getName")) .. "\t" .. type(v) .. "\t" .. s(v))
  known[tn or sn] = true
end
if type(SandboxVars) == "table" then
  local extra = {}
  for k, v in pairs(SandboxVars) do
    if not known[k] then extra[#extra+1] = tostring(k) .. "=" .. type(v) .. ":" .. tostring(v) end
  end
  table.sort(extra)
  emit("X\t" .. table.concat(extra, ","))
end
local function methods(obj, label)
  local mt = getmetatable(obj)
  local names = {}
  if type(mt) == "table" and type(mt.__index) == "table" then
    for k in pairs(mt.__index) do names[#names+1] = tostring(k) end
  elseif type(mt) == "table" then
    for k in pairs(mt) do names[#names+1] = tostring(k) end
  end
  table.sort(names)
  emit("M\t" .. label .. "\t" .. table.concat(names, " "))
end
methods(so, "SandboxOptions")
methods(so:getOptionByName("Zombies"), "enum")
methods(so:getOptionByName("FoodLootNew"), "double")
methods(so:getOptionByName("ErosionDays"), "integer")
methods(so:getOptionByName("ZombieVoronoiNoise"), "boolean")
methods(so:getOptionByName("LootItemRemovalList"), "string")
-- derived values
local parts = {}
for v = 1, 27 do so:set("DayLength", v); parts[#parts+1] = v .. ":" .. s(call(so, "getDayLengthMinutes")) end
emit("D\tdayLengthMinutes\t" .. table.concat(parts, " "))
parts = {}
for v = 1, 8 do so:set("CompostTime", v); parts[#parts+1] = v .. ":" .. s(call(so, "getCompostHours")) end
emit("D\tcompostHours\t" .. table.concat(parts, " "))
parts = {}
for v = 1, 5 do so:set("EndRegen", v); parts[#parts+1] = v .. ":" .. s(call(so, "getEnduranceRegenMultiplier")) end
emit("D\tenduranceRegen\t" .. table.concat(parts, " "))
parts = {}
for v = 1, 5 do so:set("StatsDecrease", v); parts[#parts+1] = v .. ":" .. s(call(so, "getStatsDecreaseMultiplier")) end
emit("D\tstatsDecrease\t" .. table.concat(parts, " "))
emit("D\tfirstYear\t" .. s(call(so, "getFirstYear")))
for _, fn in ipairs({"randomWaterShut", "randomElectricityShut", "randomAlarmDecay"}) do
  parts = {}
  for v = 1, 10 do
    local lo, hi = 1e18, -1e18
    for i = 1, 400 do
      local r = call(so, fn, v)
      if r == nil then lo = nil; break end
      if r < lo then lo = r end
      if r > hi then hi = r end
    end
    parts[#parts+1] = v .. ":" .. s(lo) .. ".." .. s(hi)
  end
  emit("D\t" .. fn .. "\t" .. table.concat(parts, " "))
end
-- the pages of the admin screen (shipped Lua), with the option names listed on each
if ServerSettingsScreen and ServerSettingsScreen.getSandboxSettingsTable then
  local ok, t = pcall(ServerSettingsScreen.getSandboxSettingsTable)
  if ok and type(t) == "table" then
    for i, page in ipairs(t) do
      local names = {}
      for _, st in ipairs(page.settings) do names[#names+1] = st.name end
      emit("G\t" .. i .. "\t" .. s(page.name) .. "\t" .. table.concat(names, ","))
    end
  else
    emit("G\terror\t" .. s(t))
  end
else
  emit("G\tmissing")
end
emit("done")
