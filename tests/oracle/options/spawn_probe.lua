-- What the shipped Lua spawn region loader returns on a dedicated server with the files given.
local emit = ...
local function s(v) if v == nil then return "<nil>" end return (tostring(v):gsub("[\t\r\n]", " ")) end
local function sortedKeys(t)
  local keys = {}
  for k in pairs(t) do keys[#keys+1] = k end
  table.sort(keys, function(a, b) return tostring(a) < tostring(b) end)
  return keys
end
emit("globals\t" .. type(SpawnRegionMgr) .. "\t" .. type(SpawnRegions) .. "\t" .. type(SpawnPoints) .. "\t" .. tostring(getServerName()))
local ok, regions = pcall(SpawnRegionMgr.getSpawnRegions)
emit("call\t" .. tostring(ok) .. "\t" .. type(regions))
if ok and type(regions) == "table" then
  for i, r in ipairs(regions) do
    emit("region\t" .. i .. "\t" .. s(r.name) .. "\tfile=" .. s(r.file) .. "\tserverfile=" .. s(r.serverfile) .. "\tpoints=" .. type(r.points))
    if type(r.points) == "table" then
      for _, prof in ipairs(sortedKeys(r.points)) do
        local list = r.points[prof]
        if type(list) == "table" then
          for j, p in ipairs(list) do
            local parts = {}
            if type(p) == "table" then
              for _, k in ipairs(sortedKeys(p)) do parts[#parts+1] = k .. "=" .. s(p[k]) end
            else
              parts[1] = type(p) .. ":" .. s(p)
            end
            emit("point\t" .. i .. "\t" .. s(prof) .. "\t" .. j .. "\t" .. table.concat(parts, ","))
          end
        else
          emit("point\t" .. i .. "\t" .. s(prof) .. "\tnot-a-list\t" .. type(list))
        end
      end
    end
  end
end
emit("done")
