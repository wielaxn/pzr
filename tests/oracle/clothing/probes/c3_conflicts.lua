-- c3: which body locations can be worn together. One representative item per location (first in script order); every ordered pair
-- (A worn first, then B): what is worn afterwards. Also the group's own tables (exclusive, hide, alt, multi) read for every pair.
local _ok, _err = pcall(function()
local p = newp(3)
local g = p:getBodyLocationGroup()
local reps, order, objs = {}, {}, {}
local all = getScriptManager():getAllItems()
for i = 0, all:size() - 1 do
  local sc = all:get(i)
  if tostring(sc:getItemType()) == "base:clothing" then
    local loc = tostring(sc:getBodyLocation())
    if loc ~= "nil" and loc ~= "" and not reps[loc] then reps[loc] = {sc:getFullName()}; objs[loc] = sc:getBodyLocation(); order[#order + 1] = loc
    elseif reps[loc] and #reps[loc] < 2 then reps[loc][2] = sc:getFullName() end
  end
end
table.sort(order)
ctx.emit({kind = "locs", n = #order, locs = table.concat(order, " "), group = g:size()})
local function put(full)
  local it = instanceItem(full)
  p:getInventory():AddItem(it)
  p:setWornItem(it:getBodyLocation(), it)
  return it
end
local function worn_set()
  local t = {}
  local w = p:getWornItems()
  for i = 0, w:size() - 1 do t[#t + 1] = tostring(w:getItemByIndex(i):getBodyLocation()) end
  table.sort(t)
  return t
end
local ok1, loc0 = pcall(function() return g:getLocation(objs[order[1]]) end)
ctx.emit({kind = "getLocation", ok = ok1, v = tostring(loc0)})
local function gtest(name, a, b)
  local ok, v = pcall(function() return g[name](g, a, b) end)
  if ok then return v end
  return "E"
end
for ai, a in ipairs(order) do
  local row = {kind = "pair", a = a, items = reps[a][1], both = {}, onlya = {}, onlyb = {}, none = {}, grp = {}}
  for bi, b in ipairs(order) do
    p:clearWornItems()
    local ia = put(reps[a][1])
    local ib = put(reps[b][1])
    local ws = worn_set()
    local ha, hb = false, false
    for _, l in ipairs(ws) do if l == a then ha = true end if l == b then hb = true end end
    if a == b then
      row.same = (row.same or "") .. (hb and "1" or "0")
    elseif ha and hb then row.both[#row.both + 1] = b
    elseif ha then row.onlya[#row.onlya + 1] = b
    elseif hb then row.onlyb[#row.onlyb + 1] = b
    else row.none[#row.none + 1] = b end
    -- group tables
    local la, lb = objs[a], objs[b]
    local ex = gtest("isExclusive", la, lb); local hd = gtest("isHideModel", la, lb)
    if ex == true then row.grp[#row.grp + 1] = "x" .. b end
    if hd == true then row.grp[#row.grp + 1] = "h" .. b end
  end
  row.both = table.concat(row.both, " "); row.onlya = table.concat(row.onlya, " "); row.onlyb = table.concat(row.onlyb, " "); row.none = table.concat(row.none, " "); row.grp = table.concat(row.grp, " ")
  ctx.emit(row)
end
ctx.emit({kind = "done"})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c3_conflicts", err = tostring(_err)}) end
