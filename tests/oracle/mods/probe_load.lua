-- Probe for the mods_load_baseline harness (HB-06). Runs inside the stock dedicated server through the oracle's
-- `explore` scenario once the server has started. Prints, for every mod folder the game found: the folder, whether
-- the mod object exists, its fields (the same getters as tests/oracle/misc/probes_mods.lua), then the enabled list
-- and a count of the Lua globals by kind. Only the public Lua API is used.
local emit = ...
local function tail(s)
  if s == nil then return "nil" end
  s = tostring(s)
  local i = s:find("/mods/", 1, true)
  if i then return s:sub(i + 6) end
  return s
end
local function list(l)
  if l == nil then return "nil" end
  local t = {}
  for i = 0, l:size() - 1 do t[#t + 1] = "[" .. tostring(l:get(i)) .. "]" end
  return table.concat(t, ",")
end
local dirs = getModDirectoryTable()
local rows = {}
for i = 1, #dirs do
  local d = dirs[i]
  local m = getModInfo(d)
  if m == nil then
    rows[#rows + 1] = "DIR " .. tail(d) .. " -> nil"
  else
    rows[#rows + 1] = "MOD " .. tail(d)
      .. " | id=[" .. tostring(m:getId()) .. "] name=[" .. tostring(m:getName()) .. "]"
      .. " | require=" .. list(m:getRequire())
      .. " | available=" .. tostring(m:isAvailable()) .. " vmin=" .. tostring(m:getVersionMin()) .. " vmax=" .. tostring(m:getVersionMax())
      .. " | commonDir=" .. tail(m:getCommonDir()) .. " versionDir=" .. tail(m:getVersionDir()) .. " source=" .. tostring(m:getSource())
  end
end
table.sort(rows)
for _, r in ipairs(rows) do emit(r) end
local act = getActivatedMods()
local a = {}
for i = 0, act:size() - 1 do a[#a + 1] = act:get(i) end
emit("ACTIVE " .. table.concat(a, ","))
local kinds = {}
local n = 0
for k, v in pairs(_G) do
  n = n + 1
  local t = type(v)
  kinds[t] = (kinds[t] or 0) + 1
end
local ks = {}
for k, v in pairs(kinds) do ks[#ks + 1] = k .. "=" .. v end
table.sort(ks)
emit("GLOBALS " .. n .. " " .. table.concat(ks, ","))
emit("done")
