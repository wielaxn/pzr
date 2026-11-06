-- an0: dump the animal definition tables the engine has loaded (data, class A) to a local golden, one line per table entry.
local ctx = ...
local function plain(v, depth)
  local tv = type(v)
  if tv == "number" or tv == "string" or tv == "boolean" then return v end
  if tv == "table" then
    if depth <= 0 then return "<table>" end
    local out = {}
    for k, x in pairs(v) do
      local px = plain(x, depth - 1)
      if px ~= nil then out[tostring(k)] = px end
    end
    return out
  end
  if tv == "nil" then return nil end
  return "<" .. tv .. ">"
end
local function dump(tag, t, depth)
  if type(t) ~= "table" then ctx.emit({tag = tag, v = tostring(t)}) return end
  local keys = {}
  for k in pairs(t) do keys[#keys + 1] = tostring(k) end
  table.sort(keys)
  for _, k in ipairs(keys) do
    local v = t[k]
    if v == nil then v = t[tonumber(k)] end
    ctx.emit({tag = tag, key = k, v = plain(v, depth)})
  end
end
for _, name in ipairs({"animals", "stages", "breeds", "genome"}) do dump("AD_" .. name, AnimalDefinitions[name], 5) end
local names = {}
for k, v in pairs(_G) do if type(k) == "string" and (k:find("Animal") or k:find("Hutch") or k:find("Butcher") or k:find("Ranch") or k:find("Migration") or k:find("Genome") or k:find("Farming") or k:find("Trough")) then names[#names + 1] = k end end
table.sort(names)
ctx.emit({tag = "globals", list = table.concat(names, ",")})
for _, k in ipairs(names) do
  local v = _G[k]
  if type(v) == "table" and k ~= "AnimalDefinitions" then dump("G_" .. k, v, 5) end
end
ctx.emit({tag = "done"})
