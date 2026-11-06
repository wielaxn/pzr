-- fi2: fire. Terrain and start arguments; life per update; spread (statistics); rain; the spread option; walls and furniture; zombies; smoke.
local function startfire(sq, a1, a2) return pcall(function() IsoFireManager.StartFire(cell, sq, true, a1, a2) end) end
local function readfire(sq)
  local fi = sq:getFire()
  if not fi then return nil end
  return {life = fi:getLife(), energy = fi:getEnergy(), delay = fi:getSpreadDelay()}
end
local function killfire(sq) pcall(function() sq:stopFire() end) end
-- a pool of clean outdoor squares (3 by 3 around free of objects but the floor), at least 6 apart, grouped by floor kind
local pool, byKind = {}, {}
local function clean(sq, r)
  for ax = -r, r do for ay = -r, r do
    local n = cell:getGridSquare(sq:getX() + ax, sq:getY() + ay, 0)
    if not n or not n:isOutside() or n:getObjects():size() > 1 then return false end
  end end
  return true
end
local used = {}
local function far(sq) for _, u in ipairs(used) do if math.abs(u:getX() - sq:getX()) < 5 and math.abs(u:getY() - sq:getY()) < 5 then return false end end return true end
for _, sq in ipairs(OUT) do
  if sq:getObjects():size() <= 1 and (clean(sq, 2) or (#pool < 12 and clean(sq, 1)) or (#pool < 24 and clean(sq, 0))) and far(sq) then
    used[#used + 1] = sq
    local fn = floorname(sq)
    local kind = string.gsub(fn, "_%d+$", "")
    pool[#pool + 1] = {sq = sq, kind = kind, floor = fn}
    byKind[kind] = (byKind[kind] or 0) + 1
  end
end
ctx.emit({kind = "pool", n = #pool})
for k, v in pairs(byKind) do ctx.emit({kind = "poolkind", name = k, n = v}) end
-- 1: start arguments on one square each, read after one update, put out
do
  local grid = {}
  for _, a1 in ipairs({0, 10, 25, 50, 100, 150, 200, 300, 500}) do for _, a2 in ipairs({50, 100, 250, 500, 1000, 2000}) do grid[#grid + 1] = {a1, a2} end end
  for _, p in ipairs(pool) do
    if p.kind then
      -- two squares per kind get the grid, one by one (a fire is put out before the next is lit)
    end
  end
  local done = {}
  for _, p in ipairs(pool) do
    if (done[p.kind] or 0) < 1 then
      done[p.kind] = (done[p.kind] or 0) + 1
      for _, a in ipairs(grid) do
        startfire(p.sq, a[1], a[2])
        local r = readfire(p.sq)
        ctx.emit({kind = "args", terrain = p.kind, floor = p.floor, a1 = a[1], a2 = a[2], life = r and r.life or -1, energy = r and r.energy or -1, delay = r and r.delay or -1, have = tostring(p.sq:haveFire())})
        killfire(p.sq)
      end
    end
  end
end
ctx.tick(3)
-- 2: a single fire, per update: life, energy, multiplier
do
  local p = pool[#pool]
  startfire(p.sq, 100, 500)
  for k = 0, 120 do
    local r = readfire(p.sq)
    ctx.emit({kind = "rate", k = k, life = r and r.life or -1, energy = r and r.energy or -1, mult = gt:getMultiplier(), tmult = gt:getThirtyFPSMultiplier(), tod = gt:getTimeOfDay()})
    if not r then break end
    ctx.tick(1)
  end
  killfire(p.sq)
end
ctx.tick(3)
-- 3: spread statistics: batches of fires on the pool squares, sampled every update for the neighbours
local function batch(tag, squares, a1, a2, ticks)
  local fires = {}
  for _, p in ipairs(squares) do
    startfire(p.sq, a1, a2)
    local r = readfire(p.sq) or {}
    fires[#fires + 1] = {sq = p.sq, kind = p.kind, ign = {}, start = r, last = 0}
  end
  for t = 1, ticks do
    ctx.tick(1)
    local alive = 0
    for _, f in ipairs(fires) do
      local own = readfire(f.sq)
      if own then f.last = t; alive = alive + 1 end
      for dx = -2, 2 do for dy = -2, 2 do
        if dx ~= 0 or dy ~= 0 then
          local key = dx .. "," .. dy
          if not f.ign[key] then
            local n = cell:getGridSquare(f.sq:getX() + dx, f.sq:getY() + dy, 0)
            if n and n:haveFire() then f.ign[key] = t end
          end
        end
      end end
    end
    if alive == 0 then
      local anyN = false
      for _, f in ipairs(fires) do for dx = -2, 2 do for dy = -2, 2 do
        local n = cell:getGridSquare(f.sq:getX() + dx, f.sq:getY() + dy, 0)
        if n and n:haveFire() then anyN = true end
      end end end
      if not anyN then break end
    end
  end
  for i, f in ipairs(fires) do
    local parts = {}
    for key, t in pairs(f.ign) do parts[#parts + 1] = key .. "@" .. t end
    table.sort(parts)
    ctx.emit({kind = "batch", tag = tag, i = i, terrain = f.kind, x = f.sq:getX(), y = f.sq:getY(), life0 = f.start.life or -1, energy0 = f.start.energy or -1, delay0 = f.start.delay or -1, ownlast = f.last, ign = table.concat(parts, " ")})
  end
  -- clear everything the batch lit
  for _, f in ipairs(fires) do for dx = -3, 3 do for dy = -3, 3 do
    local n = cell:getGridSquare(f.sq:getX() + dx, f.sq:getY() + dy, 0)
    if n and n:haveFire() then killfire(n) end
  end end end
  ctx.tick(2)
end
local streets, naturals = {}, {}
for _, p in ipairs(pool) do if string.find(p.kind, "street") then streets[#streets + 1] = p else naturals[#naturals + 1] = p end end
ctx.emit({kind = "pools", street = #streets, other = #naturals})
local function slice(t, a, b) local r = {} for i = a, math.min(b, #t) do r[#r + 1] = t[i] end return r end
batch("street_100_500", slice(streets, 1, 12), 100, 500, 400)
batch("street_200_500", slice(streets, 13, 24), 200, 500, 400)
batch("street_300_1000", slice(streets, 25, 36), 300, 1000, 600)
batch("other_100_500", naturals, 100, 500, 400)
-- rain: the same fires under a forced rain
do
  local cm = getClimateManager()
  local precip = cm:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY)
  precip:setEnableAdmin(true); precip:setAdminValue(1.0)
  ctx.tick(20)
  ctx.emit({kind = "rainstate", raining = cm:isRaining(), rain = cm:getRainIntensity()})
  batch("street_200_500_rain1", slice(streets, 1, 12), 200, 500, 400)
  precip:setAdminValue(0.3); ctx.tick(10)
  batch("street_200_500_rain03", slice(streets, 13, 24), 200, 500, 400)
  precip:setEnableAdmin(false); precip:setAdminValue(0); ctx.tick(10)
end
-- the sandbox spread option off
do
  opt("FireSpread", false)
  batch("street_200_500_nospread", slice(streets, 1, 12), 200, 500, 400)
  opt("FireSpread", true)
end
-- 4: indoor squares: floor kinds, walls and furniture
do
  local inside = {}
  for _, sq in ipairs(INN) do
    if #inside < 14 and far(sq) then used[#used + 1] = sq; inside[#inside + 1] = {sq = sq, kind = "indoor:" .. floorname(sq) .. ":" .. objnames(sq)} end
  end
  local before = {}
  for i, p in ipairs(inside) do before[i] = objnames(p.sq) end
  batch("indoor_100_500", inside, 100, 500, 600)
  for i, p in ipairs(inside) do ctx.emit({kind = "indoor_after", i = i, before = before[i], after = objnames(p.sq), burnt = (function() local ok, v = pcall(function() return p.sq:Is(IsoFlagType.burntOut) end) return ok and tostring(v) or "err" end)()}) end
end
-- 5: characters in a fire
do
  local zs = {}
  for i = 1, 4 do
    local p = streets[i]
    if p then
      local ok, zl = pcall(function() return addZombiesInOutfit(p.sq:getX() + 0.5, p.sq:getY() + 0.5, 0, 1, "", 50, false, false, false, false, false, false, 1.0) end)
      if ok and zl and zl:size() > 0 then zs[#zs + 1] = {z = zl:get(0), sq = p.sq} end
    end
  end
  ctx.emit({kind = "zombies", n = #zs})
  for i, e in ipairs(zs) do
    ctx.emit({kind = "zinfo", i = i, health = e.z:getHealth(), killrate = e.z:getFireKillRate(), spread = e.z:getFireSpreadProbability(), onfire = tostring(e.z:isOnFire()), sq = tostring(e.z:getCurrentSquare() ~= nil)})
  end
  for i, e in ipairs(zs) do if i <= 2 then startfire(e.sq, 200, 500) else pcall(function() e.z:SetOnFire() end) end end
  for t = 1, 300 do
    ctx.tick(1)
    if t % 10 == 0 or t <= 5 then
      for i, e in ipairs(zs) do
        ctx.emit({kind = "zburn", t = t, i = i, mode = i <= 2 and "ground" or "set", health = e.z:getHealth(), onfire = tostring(e.z:isOnFire()), dead = tostring(e.z:isDead()), fire = tostring(e.sq:haveFire())})
      end
    end
  end
  local p = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), OUT[3]:getX() + 0.5, OUT[3]:getY() + 0.5, 0)
  ctx.emit({kind = "pinfo", killrate = p:getFireKillRate(), spread = p:getFireSpreadProbability(), health = p:getBodyDamage():getHealth()})
  pcall(function() p:SetOnFire() end)
  for t = 1, 60 do
    pcall(function() p:update() end)
    if t % 5 == 0 or t <= 3 then ctx.emit({kind = "pburn", t = t, onfire = tostring(p:isOnFire()), health = p:getBodyDamage():getHealth(), pain = p:getStats():get(CharacterStat.PAIN), overall = p:getBodyDamage():getOverallBodyHealth()}) end
  end
end
-- 6: smoke
do
  local p = pool[3]
  if p then
    local ok = pcall(function() IsoFireManager.StartSmoke(cell, p.sq, true, 100, 500) end)
    local row = {kind = "smoke", ok = ok, objs = objnames(p.sq), fire = tostring(p.sq:haveFire())}
    ctx.emit(row)
    for t = 1, 60 do ctx.tick(10); local r = readfire(p.sq); ctx.emit({kind = "smoke_t", t = t * 10, life = r and r.life or -1, energy = r and r.energy or -1, objs = objnames(p.sq)}); if not r then break end end
  end
end
