-- Experiment M1/M2: reads every mod folder the game finds through getModDirectoryTable / getModInfo and prints the
-- values of the mod object, the active mod list, and the markers the mods' Lua files left.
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
local function try(f, ...)
  local ok, v = pcall(f, ...)
  if ok then return v end
  return "ERR:" .. tostring(v)
end
local dirs = getModDirectoryTable()
local rows = {}
for i = 1, #dirs do
  local d = dirs[i]
  local m = getModInfo(d)
  if m == nil then
    rows[#rows + 1] = "DIR " .. tail(d) .. " -> nil"
  else
    local packs, tds = tostring(m:getPacks():size()), tostring(m:getTileDefs():size())
    local posters = {}
    for j = 0, m:getPosterCount() - 1 do posters[#posters + 1] = tail(m:getPoster(j)) end
    rows[#rows + 1] = "MOD " .. tail(d)
      .. " | id=[" .. tostring(m:getId()) .. "] name=[" .. tostring(m:getName()) .. "] desc=[" .. tostring(m:getDescription()) .. "]"
      .. " | author=[" .. tostring(m:getAuthor()) .. "] modversion=[" .. tostring(m:getModVersion()) .. "] url=[" .. tostring(m:getUrl())
      .. "] category=[" .. tostring(m:getCategory()) .. "] icon=[" .. tail(m:getIcon()) .. "]"
      .. " | posters=" .. table.concat(posters, ",") .. " | require=" .. list(m:getRequire()) .. " incompatible=" .. list(m:getIncompatible())
      .. " after=" .. list(m:getLoadAfter()) .. " before=" .. list(m:getLoadBefore())
      .. " | available=" .. tostring(m:isAvailable()) .. " vmin=" .. tostring(m:getVersionMin()) .. " vmax=" .. tostring(m:getVersionMax())
      .. " | packs=" .. packs .. " tiledefs=" .. tds
      .. " | commonDir=" .. tail(m:getCommonDir()) .. " versionDir=" .. tail(m:getVersionDir()) .. " source=" .. tostring(m:getSource())
      .. " workshop=[" .. tostring(m:getWorkshopID()) .. "]"
  end
end
table.sort(rows)
for _, r in ipairs(rows) do emit(r) end
local act = getActivatedMods()
local a = {}
for i = 0, act:size() - 1 do a[#a + 1] = act:get(i) end
emit("ACTIVE " .. table.concat(a, ","))
emit("LOG " .. table.concat(ZZM_LOG or {}, ","))
for _, id in ipairs({ "zzm_realid", "zzm_dupid", "undefined_id", "zzm_x", "zzm_keys2", "ExampleMod", "zzm_a", "ZZM_A" }) do
  local m = try(getModInfoByID, id)
  if type(m) == "string" or m == nil then emit("BYID " .. id .. " -> " .. tostring(m))
  else emit("BYID " .. id .. " -> " .. tail(m:getDir()) .. " name=[" .. tostring(m:getName()) .. "] avail=" .. tostring(m:isAvailable())) end
end
emit("done")
