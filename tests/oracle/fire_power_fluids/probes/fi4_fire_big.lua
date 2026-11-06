-- fi3: fire statistics with big pools; the child fire's numbers; life under rain; a zombie in a fire; burning per update; plumbing by sprite name.
local function startfire(sq, a1, a2) return pcall(function() IsoFireManager.StartFire(cell, sq, true, a1, a2) end) end
local function readfire(sq)
  local fi = sq:getFire()
  if not fi then return nil end
  return {life = fi:getLife(), energy = fi:getEnergy(), delay = fi:getSpreadDelay()}
end
local function killfire(sq) pcall(function() sq:stopFire() end) end
local pool, used = {}, {}
local function far(sq) for _, u in ipairs(used) do if math.abs(u:getX() - sq:getX()) < 4 and math.abs(u:getY() - sq:getY()) < 4 then return false end end return true end
local function plain(sq, r)
  for ax = -r, r do for ay = -r, r do
    local n = cell:getGridSquare(sq:getX() + ax, sq:getY() + ay, 0)
    if not n or not n:isOutside() or n:getObjects():size() > 1 then return false end
  end end
  return true
end
for _, sq in ipairs(OUT) do
  if sq:getObjects():size() <= 1 and (plain(sq, 1) or (#pool >= 6 and sq:getObjects():size() <= 1)) and far(sq) then
    used[#used + 1] = sq
    pool[#pool + 1] = {sq = sq, kind = (string.gsub(floorname(sq), "_%d+$", ""))}
  end
end
local byKind = {}
for _, p in ipairs(pool) do byKind[p.kind] = byKind[p.kind] or {}; table.insert(byKind[p.kind], p) end
for k, v in pairs(byKind) do ctx.emit({kind = "pool3", name = k, n = #v}) end
local function slice(t, a, b) local r = {} for i = a, math.min(b, #t) do r[#r + 1] = t[i] end return r end
local function batch(tag, squares, a1, a2, ticks)
  local fires = {}
  for _, p in ipairs(squares) do
    startfire(p.sq, a1, a2)
    local r = readfire(p.sq) or {}
    fires[#fires + 1] = {sq = p.sq, kind = p.kind, ign = {}, kids = {}, e = r.energy, esteps = {}, start = r, life60 = nil, last = 0}
  end
  for t = 1, ticks do
    ctx.tick(1)
    local alive = 0
    for _, f in ipairs(fires) do
      local own = readfire(f.sq)
      if own then
        f.last = t; alive = alive + 1
        if own.energy ~= f.e then f.esteps[#f.esteps + 1] = t .. ":" .. own.energy; f.e = own.energy end
        if t == 60 then f.life60 = own.life end
      end
      for dx = -2, 2 do for dy = -2, 2 do
        if dx ~= 0 or dy ~= 0 then
          local key = dx .. "," .. dy
          if not f.ign[key] then
            local n = cell:getGridSquare(f.sq:getX() + dx, f.sq:getY() + dy, 0)
            if n and n:haveFire() then
              f.ign[key] = t
              local k = readfire(n)
              f.kids[#f.kids + 1] = key .. "@" .. t .. "=" .. (k and (k.energy .. "/" .. k.life .. "/" .. k.delay) or "?")
            end
          end
        end
      end end
    end
    if alive == 0 and t > 20 then
      local anyN = false
      for _, f in ipairs(fires) do for dx = -3, 3 do for dy = -3, 3 do
        local n = cell:getGridSquare(f.sq:getX() + dx, f.sq:getY() + dy, 0)
        if n and n:haveFire() then anyN = true end
      end end end
      if not anyN then break end
    end
  end
  for i, f in ipairs(fires) do
    ctx.emit({kind = "batch3", tag = tag, i = i, terrain = f.kind, life0 = f.start.life or -1, energy0 = f.start.energy or -1, delay0 = f.start.delay or -1, ownlast = f.last, life60 = f.life60 or -1, esteps = table.concat(f.esteps, " "), kids = table.concat(f.kids, " ")})
  end
  for _, f in ipairs(fires) do for dx = -4, 4 do for dy = -4, 4 do
    local n = cell:getGridSquare(f.sq:getX() + dx, f.sq:getY() + dy, 0)
    if n and n:haveFire() then killfire(n) end
  end end end
  ctx.tick(3)
end
local nat, str = byKind["blends_natural_01"] or {}, byKind["blends_street_01"] or {}
ctx.emit({kind = "pool6", nat = #nat, str = #str, total = #pool})
local cm = getClimateManager()
local precip = cm:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY)
local third = math.max(1, math.floor(#nat / 3))
batch("nat_100_500", slice(nat, 1, third), 100, 500, 450)
precip:setEnableAdmin(true); precip:setAdminValue(1.0); ctx.tick(20)
batch("nat_100_500_rain", slice(nat, third + 1, 2 * third), 100, 500, 450)
precip:setEnableAdmin(false); precip:setAdminValue(0); ctx.tick(10)
opt("FireSpread", false)
batch("nat_100_500_nospread", slice(nat, 2 * third + 1, #nat), 100, 500, 450)
opt("FireSpread", true)
batch("str_200_500", slice(str, 1, 14), 200, 500, 450)
-- a zombie next to the bot's area, then a fire under it
do
  local zs = {}
  for i = 1, 6 do
    local sq = OUT[i * 2]
    if sq then
      local ok, zl = pcall(function() return addZombiesInOutfit(sq:getX(), sq:getY(), 0, 1, "Generic01", 0, false, false, false, false, false, false, 1.0) end)
      ctx.emit({kind = "zspawn", i = i, ok = ok, n = (ok and zl) and zl:size() or -1})
      if ok and zl and zl:size() > 0 then zs[#zs + 1] = {z = zl:get(0), sq = sq} end
    end
  end
  ctx.emit({kind = "zombies3", n = #zs})
  for i, e in ipairs(zs) do
    ctx.emit({kind = "zinfo", i = i, health = e.z:getHealth(), killrate = e.z:getFireKillRate(), spread = e.z:getFireSpreadProbability(), onfire = tostring(e.z:isOnFire())})
  end
  for i, e in ipairs(zs) do if i % 2 == 1 then startfire(e.sq, 200, 500) else pcall(function() e.z:SetOnFire() end) end end
  for t = 1, 300 do
    ctx.tick(1)
    if t % 10 == 0 or t <= 3 then
      for i, e in ipairs(zs) do
        ctx.emit({kind = "zburn3", t = t, i = i, mode = (i % 2 == 1) and "ground" or "set", health = e.z:getHealth(), onfire = tostring(e.z:isOnFire()), dead = tostring(e.z:isDead()), fire = tostring(e.sq:haveFire())})
      end
    end
  end
  for _, e in ipairs(zs) do killfire(e.sq) end
end
