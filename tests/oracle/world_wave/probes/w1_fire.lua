-- w1: fire. E start energy against tile properties; A/B spread chance and delay, FireSpread option, rain; F what burns indoors; C zombies; D the bot.
-- run with --sandbox Zombies=3 (addZombiesInOutfit returns nothing with Zombies=6)
local function startfire(sq, a1, a2) return pcall(function() IsoFireManager.StartFire(cell, sq, true, a1, a2) end) end
local function readfire(sq)
  local fi = sq:getFire()
  if not fi then return nil end
  return {life = fi:getLife(), energy = fi:getEnergy(), delay = fi:getSpreadDelay()}
end
local function killfire(sq) pcall(function() sq:stopFire() end) end
local function props(o)
  local r = {}
  pcall(function()
    local p = o:getSprite():getProperties()
    local names = p:getPropertyNames()
    for i = 0, names:size() - 1 do
      local n = tostring(names:get(i))
      local v = ""
      pcall(function() v = tostring(p:Val(n)) end)
      r[#r + 1] = n .. (v ~= "" and ("=" .. v) or "")
    end
  end)
  table.sort(r)
  return table.concat(r, ";")
end
local function flags(o)
  local r = {}
  pcall(function()
    local p = o:getSprite():getProperties()
    for _, n in ipairs({"IsMoveAble", "BlocksPlacement", "CanBreak", "solid", "collideN", "collideW", "WallN", "WallW", "WallNW", "wallN", "wallW", "Flammable", "burnable", "FireRelated"}) do
      if p:Is(n) then r[#r + 1] = n end
    end
  end)
  return table.concat(r, ",")
end

-- ---------- E: start energy against the properties of the object on the square
do
  local list = sites(3, 50, function(sq)
    if not sq:isOutside() or sq:isInARoom() or not sq:isFree(false) then return false end
    local n = sq:getObjects():size()
    return n == 2 or n == 3
  end, 80)
  local nbonus = 0
  for i, sq in ipairs(list) do
    local fl = floorname(sq)
    if string.find(fl, "blends_natural") then
      startfire(sq, 100, 500)
      local r = readfire(sq) or {}
      killfire(sq)
      local objs = sq:getObjects()
      local desc = {}
      for k = 1, objs:size() - 1 do
        local o = objs:get(k)
        local sp = "?"
        pcall(function() sp = o:getSprite():getName() end)
        local vegf, hid = "?", "?"
        pcall(function() vegf = tostring(o:getSprite():getProperties():Is(IsoFlagType.vegitation)) end)
        pcall(function() hid = tostring(o:isHidden()) end)
        desc[#desc + 1] = tostring(o:getObjectName()) .. ":" .. sp .. "{veg=" .. vegf .. ",hidden=" .. hid .. ";" .. props(o) .. "}"
      end
      ctx.emit({kind = "e_start", i = i, floor = fl, floorprops = props(sq:getFloor()), energy = r.energy or -1, life = r.life or -1, objs = table.concat(desc, " | ")})
    end
  end
  ctx.tick(3)
end

-- ---------- A / B: pools of fresh squares
local naturals = sites(5, 52, function(sq)
  return sq:isOutside() and not sq:isInARoom() and sq:getObjects():size() == 1 and sq:isFree(false) and string.find(floorname(sq), "blends_natural") ~= nil
end, 400)
local streets = sites(5, 52, function(sq)
  return sq:isOutside() and not sq:isInARoom() and sq:getObjects():size() == 1 and sq:isFree(false) and string.find(floorname(sq), "blends_street") ~= nil
end, 100)
ctx.emit({kind = "pools", nat = #naturals, str = #streets})
do
  local sq = naturals[1]
  if sq then
    startfire(sq, 100, 500)
    local fi = sq:getFire()
    ctx.emit({kind = "fire_methods", v = methods(fi)})
    killfire(sq)
  end
end

local cm = getClimateManager()
local precip = cm:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY)
local function setrain(v)
  if v > 0 then precip:setEnableAdmin(true); precip:setAdminValue(v) else precip:setEnableAdmin(false); precip:setAdminValue(0) end
  ctx.tick(20)
end
local function nbrinfo(n)
  local objs = n:getObjects():size()
  return floorname(n) .. "#" .. objs
end
local function batch(tag, squares, a1, a2, ticks)
  local fires = {}
  for _, sq in ipairs(squares) do
    startfire(sq, a1, a2)
    local r = readfire(sq) or {}
    fires[#fires + 1] = {sq = sq, ign = {}, kids = {}, ser = {}, e0 = r.energy or -1, l0 = r.life or -1, d0 = r.delay or -1, last = 0, nb = {}}
    for dx = -2, 2 do for dy = -2, 2 do
      if dx ~= 0 or dy ~= 0 then
        local n = cell:getGridSquare(sq:getX() + dx, sq:getY() + dy, 0)
        if n then fires[#fires].nb[dx .. "," .. dy] = nbrinfo(n) end
      end
    end end
  end
  for t = 1, ticks do
    ctx.tick(1)
    for _, f in ipairs(fires) do
      local own = readfire(f.sq)
      if own then
        f.last = t
        f.ser[#f.ser + 1] = own.delay .. "/" .. own.energy
      end
      if t <= 260 then
        for dx = -2, 2 do for dy = -2, 2 do
          if dx ~= 0 or dy ~= 0 then
            local key = dx .. "," .. dy
            if not f.ign[key] then
              local n = cell:getGridSquare(f.sq:getX() + dx, f.sq:getY() + dy, 0)
              if n and n:haveFire() then
                f.ign[key] = t
                local k = readfire(n)
                f.kids[#f.kids + 1] = key .. "@" .. t .. "=" .. (k and (k.energy .. "/" .. k.life .. "/" .. k.delay) or "?") .. "~" .. (f.nb[key] or "?")
              end
            end
          end
        end end
      end
    end
  end
  for i, f in ipairs(fires) do
    ctx.emit({kind = "spread", tag = tag, i = i, floor = floorname(f.sq), e0 = f.e0, l0 = f.l0, d0 = f.d0, ownlast = f.last, nkids = #f.kids, kids = table.concat(f.kids, " "),
              ser = table.concat(f.ser, " ")})
  end
  for _, f in ipairs(fires) do for dx = -5, 5 do for dy = -5, 5 do
    local n = cell:getGridSquare(f.sq:getX() + dx, f.sq:getY() + dy, 0)
    if n and n:haveFire() then killfire(n) end
  end end end
  ctx.tick(3)
end
local function shuffle(t)
  for i = #t, 2, -1 do local j = ZombRand(i) + 1; t[i], t[j] = t[j], t[i] end
  return t
end
shuffle(naturals)
local G = math.max(1, math.floor(#naturals / 5))
local function grp(k) local r = {} for i = (k - 1) * G + 1, math.min(#naturals, k * G) do r[#r + 1] = naturals[i] end return r end
batch("grass_dry", grp(1), 100, 500, 220)
opt("FireSpread", false)
batch("grass_nospread", grp(2), 100, 500, 220)
opt("FireSpread", true)
setrain(0.1); batch("grass_rain0.1", grp(3), 100, 500, 220)
setrain(0.3); batch("grass_rain0.3", grp(4), 100, 500, 220)
setrain(1.0); batch("grass_rain1.0", grp(5), 100, 500, 220)
setrain(0)
do
  local h = math.floor(#streets / 2)
  local a, b = {}, {}
  for i, s in ipairs(streets) do if i <= h then a[#a + 1] = s else b[#b + 1] = s end end
  batch("street_dry_200", a, 200, 500, 220)
  setrain(0.5); batch("street_rain0.5_200", b, 200, 500, 220); setrain(0)
end

-- ---------- F: what burns indoors (objects before and after a 500-life fire on the square)
do
  local inn = sites(5, 52, function(sq) return sq:isInARoom() and sq:getObjects():size() >= 2 end, 60)
  local rec = {}
  for _, sq in ipairs(inn) do
    local objs, before = sq:getObjects(), {}
    for k = 0, objs:size() - 1 do
      local o = objs:get(k)
      local sp = "?"
      pcall(function() sp = o:getSprite():getName() end)
      before[#before + 1] = {name = tostring(o:getObjectName()), sprite = sp, props = props(o), o = o}
    end
    startfire(sq, 100, 500)
    rec[#rec + 1] = {sq = sq, before = before}
  end
  ctx.tick(230)
  for i, r in ipairs(rec) do
    local objs, after = r.sq:getObjects(), {}
    for k = 0, objs:size() - 1 do
      local o = objs:get(k)
      local sp = "?"
      pcall(function() sp = o:getSprite():getName() end)
      after[#after + 1] = sp
    end
    local afterset = {}
    for _, s in ipairs(after) do afterset[s] = true end
    for _, b in ipairs(r.before) do
      ctx.emit({kind = "f_burn", i = i, sq = r.sq:getX() .. "," .. r.sq:getY(), cls = b.name, sprite = b.sprite, stayed = afterset[b.sprite] == true, props = b.props})
    end
    ctx.emit({kind = "f_after", i = i, after = table.concat(after, "|")})
  end
  for _, r in ipairs(rec) do for dx = -5, 5 do for dy = -5, 5 do
    local n = cell:getGridSquare(r.sq:getX() + dx, r.sq:getY() + dy, 0)
    if n and n:haveFire() then killfire(n) end
  end end end
  ctx.tick(3)
end

-- ---------- C: zombies and fire
do
  local spots = sites(6, 40, function(sq) return sq:isOutside() and not sq:isInARoom() and sq:getObjects():size() == 1 and sq:isFree(false) end, 8)
  local function zombie(sq, dx, dy)
    local ok, zl = pcall(function() return addZombiesInOutfit(sq:getX() + (dx or 0) + 0.5, sq:getY() + (dy or 0) + 0.5, 0, 1, "", 50, false, false, false, false, false, false, 1.0) end)
    if ok and zl and zl:size() > 0 then return zl:get(0) end
    return nil
  end
  local z1, z2, z3, z4 = zombie(spots[1]), zombie(spots[2]), zombie(spots[2], 1, 0), zombie(spots[2], 3, 0)
  ctx.emit({kind = "z_made", z1 = z1 ~= nil, z2 = z2 ~= nil, z3 = z3 ~= nil, z4 = z4 ~= nil})
  if z1 then
    ctx.emit({kind = "z_info", health = z1:getHealth(), killrate = z1:getFireKillRate(), spread = z1:getFireSpreadProbability(), onfire = tostring(z1:isOnFire())})
    ctx.emit({kind = "z_methods", v = methods(z1)})
    startfire(z1:getCurrentSquare() or spots[1], 200, 500)
  end
  if z2 then pcall(function() z2:SetOnFire() end) end
  local zs = {z1, z2, z3, z4}
  for t = 1, 400 do
    ctx.tick(1)
    if t <= 3 or t % 10 == 0 then
      local row = {}
      for i = 1, 4 do
        local z = zs[i]
        if z then row[#row + 1] = string.format("z%d:%.2f/%s/%s", i, z:getHealth(), tostring(z:isOnFire()), tostring(z:isDead())) end
      end
      ctx.emit({kind = "z_burn", t = t, row = table.concat(row, " ")})
    end
  end
  for _, sq in ipairs(spots) do for dx = -3, 3 do for dy = -3, 3 do
    local n = cell:getGridSquare(sq:getX() + dx, sq:getY() + dy, 0)
    if n and n:haveFire() then killfire(n) end
  end end end
end

-- ---------- D: the bot on a burning square
do
  local sq = bot:getCurrentSquare()
  local function row(t)
    local hp = -1
    pcall(function() hp = bot:getBodyDamage():getOverallBodyHealth() end)
    ctx.emit({kind = "d_bot", t = t, onfire = tostring(bot:isOnFire()), health = hp, fire = tostring(sq:haveFire())})
  end
  row(0)
  startfire(sq, 100, 500)
  for t = 1, 120 do
    ctx.tick(1)
    if t <= 5 or t % 10 == 0 then row(t) end
  end
  killfire(sq)
  for t = 1, 60 do
    ctx.tick(1)
    if t % 10 == 0 then row(120 + t) end
  end
end
