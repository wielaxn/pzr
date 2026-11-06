-- lo6: dump the distribution tables (data) plus per-item facts the model needs
local ctx = ...
local names = {}
local function noteItems(d)
  if type(d) ~= "table" then return end
  if type(d.items) == "table" then
    for i = 1, #d.items, 2 do if type(d.items[i]) == "string" then names[d.items[i]] = true end end
  end
  if type(d.junk) == "table" then noteItems(d.junk) end
  if type(d.bags) == "table" then noteItems(d.bags) end
end
local function copyDist(d)
  local o = {}
  for k, v in pairs(d) do
    if k == "items" then
      local a = {}
      for i = 1, #v do a[i] = v[i] end
      o.items = a
    elseif k == "junk" or k == "bags" then
      o[k] = copyDist(v)
    elseif k == "procList" then
      local a = {}
      for i = 1, #v do
        local e = {}
        for kk, vv in pairs(v[i]) do e[kk] = vv end
        a[i] = e
      end
      o.procList = a
    elseif type(v) == "number" or type(v) == "string" or type(v) == "boolean" then
      o[k] = v
    end
  end
  return o
end
local S = Distributions[1]
local nrooms, ncont = 0, 0
local rk = {}
for r in pairs(S) do rk[#rk+1] = r end
table.sort(rk)
for _, r in ipairs(rk) do
  local rv = S[r]
  if type(rv) == "table" then
    if rv.rolls then
      ctx.emit({kind="top", name=r, dist=copyDist(rv)}); noteItems(rv)
    else
      local meta = {}
      local ck = {}
      for c, cv in pairs(rv) do
        if type(cv) == "table" and (cv.procedural or cv.rolls) then ck[#ck+1] = c
        elseif type(cv) ~= "table" then meta[c] = cv end
      end
      table.sort(ck)
      ctx.emit({kind="room", name=r, meta=meta, containers=ck})
      nrooms = nrooms + 1
      for _, c in ipairs(ck) do
        ctx.emit({kind="dist", room=r, cont=c, dist=copyDist(rv[c])}); noteItems(rv[c]); ncont = ncont + 1
      end
    end
  end
  if (nrooms % 40) == 0 then ctx.tick(1) end
end
local pk = {}
for n in pairs(ProceduralDistributions.list) do pk[#pk+1] = n end
table.sort(pk)
for i, n in ipairs(pk) do
  ctx.emit({kind="plist", name=n, dist=copyDist(ProceduralDistributions.list[n])}); noteItems(ProceduralDistributions.list[n])
  if (i % 100) == 0 then ctx.tick(1) end
end
local nk = {}
for n in pairs(names) do nk[#nk+1] = n end
table.sort(nk)
local sm = getScriptManager()
for i, n in ipairs(nk) do
  local it = sm:FindItem(n)
  local rec = {kind="item", name=n, exists = it ~= nil}
  local okm, m = pcall(function() return ItemPicker.getLootModifier(n) end)
  rec.mod = okm and m or -1
  if it then
    local function g(k, f) local ok, v = pcall(f) if ok then rec[k] = v end end
    g("weight", function() return it:getActualWeight() end)
    g("count", function() return it:getCount() end)
    g("type", function() return it:getTypeString() end)
    g("full", function() return it:getFullName() end)
    g("obsolete", function() return it:isObsolete() end)
    g("spawnwith", function() local v = it:getSpawnWith() if v and v ~= "" then return v end return nil end)
    g("media", function() local v = it:getRecordedMediaCat() if v and v ~= "" then return v end return nil end)
    g("nozed", function() return it:hasTag(ItemTag.MORE_WHEN_NO_ZOMBIES) end)
    g("ignoredens", function() return it:ignoreZombieDensity() end)
  elseif string.sub(n, -5) == "Empty" then
    local base = string.sub(n, 1, -6)
    local bi = sm:FindItem(base)
    rec.base = base
    rec.base_exists = bi ~= nil
    if bi then
      local ok, v = pcall(function() return bi:containsComponent(ComponentType.FluidContainer) end)
      rec.base_fluid = ok and v or false
      local ok2, w = pcall(function() return bi:getActualWeight() end)
      if ok2 then rec.base_weight = w end
      local ok3, f = pcall(function() return bi:getFullName() end)
      if ok3 then rec.base_full = f end
      local ok4, nz = pcall(function() return bi:hasTag(ItemTag.MORE_WHEN_NO_ZOMBIES) end)
      rec.base_nozed = ok4 and nz or false
      local ok5, c = pcall(function() return bi:getCount() end)
      if ok5 then rec.base_count = c end
    end
  end
  ctx.emit(rec)
  if (i % 400) == 0 then ctx.tick(1) end
end
ctx.emit({kind="summary", rooms=nrooms, dists=ncont, plists=#pk, items=#nk})
