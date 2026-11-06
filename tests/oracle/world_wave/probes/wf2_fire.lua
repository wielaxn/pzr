-- wf2: fire, second pass. G1 life/energy series and the end of every fire in a dry group (why some fires end early); G2 weak rain and rain started while burning;
-- G3 vegetation flag by name; G4 street with FireSpread off; G5 neighbour tiles and the kid's numbers.
local function startfire(sq, a1, a2) return pcall(function() IsoFireManager.StartFire(cell, sq, true, a1, a2) end) end
local function readfire(sq)
  local fi = sq:getFire()
  if not fi then return nil end
  return {life = fi:getLife(), energy = fi:getEnergy(), delay = fi:getSpreadDelay()}
end
local function killfire(sq) pcall(function() sq:stopFire() end) end
local cm = getClimateManager()
local precip = cm:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY)
local function setrain(v)
  precip:setEnableAdmin(true); precip:setAdminValue(v)
  ctx.tick(20)
end
local function clearfires(list)
  for _, sq in ipairs(list) do for dx = -5, 5 do for dy = -5, 5 do
    local n = cell:getGridSquare(sq:getX() + dx, sq:getY() + dy, 0)
    if n and n:haveFire() then killfire(n) end
  end end end
  ctx.tick(3)
end
local naturals = sites(5, 52, function(sq)
  return sq:isOutside() and not sq:isInARoom() and sq:getObjects():size() == 1 and sq:isFree(false) and string.find(floorname(sq), "blends_natural") ~= nil
end, 400)
local streets = sites(5, 52, function(sq)
  return sq:isOutside() and not sq:isInARoom() and sq:getObjects():size() == 1 and sq:isFree(false) and string.find(floorname(sq), "blends_street") ~= nil
end, 100)
ctx.emit({kind = "g_pools", nat = #naturals, str = #streets})
local used = 0
local function take(n)
  local r = {}
  for i = 1, n do used = used + 1; if naturals[used] then r[#r + 1] = naturals[used] end end
  return r
end
local function shuffle(t) for i = #t, 2, -1 do local j = ZombRand(i) + 1; t[i], t[j] = t[j], t[i] end return t end
shuffle(naturals)

-- G1: dry group with the life series
do
  local group = take(60)
  local fires = {}
  for _, sq in ipairs(group) do
    startfire(sq, 100, 500)
    local r = readfire(sq) or {}
    fires[#fires + 1] = {sq = sq, e0 = r.energy or -1, d0 = r.delay or -1, life = {}, floors = {}, dead = nil, kids = {}, ign = {}}
  end
  for t = 1, 200 do
    ctx.tick(1)
    for _, f in ipairs(fires) do
      local own = readfire(f.sq)
      if own then
        if t % 10 == 0 or t <= 3 then f.life[#f.life + 1] = t .. ":" .. own.life .. "/" .. own.energy end
      elseif not f.dead then
        f.dead = t
        f.deadfloor = floorname(f.sq)
        f.deadobjs = f.sq:getObjects():size()
      end
      if t <= 120 then
        for dx = -1, 1 do for dy = -1, 1 do
          if dx ~= 0 or dy ~= 0 then
            local key = dx .. "," .. dy
            if not f.ign[key] then
              local n = cell:getGridSquare(f.sq:getX() + dx, f.sq:getY() + dy, 0)
              if n and n:haveFire() then f.ign[key] = t; f.kids[#f.kids + 1] = key .. "@" .. t end
            end
          end
        end end
      end
    end
  end
  for i, f in ipairs(fires) do
    ctx.emit({kind = "g1", i = i, e0 = f.e0, d0 = f.d0, dead = f.dead or -1, deadfloor = f.deadfloor or "", deadobjs = f.deadobjs or -1, kids = table.concat(f.kids, " "), life = table.concat(f.life, " ")})
  end
  clearfires(group)
end

-- G2: weak rain, and rain that starts while the fire burns
for _, lv in ipairs({0.01, 0.02, 0.05}) do
  setrain(lv)
  local group = take(25)
  local fires = {}
  for _, sq in ipairs(group) do startfire(sq, 100, 500); fires[#fires + 1] = {sq = sq, lit = false, first = -1} end
  for t = 1, 200 do
    ctx.tick(1)
    for _, f in ipairs(fires) do
      if not f.lit then
        for dx = -1, 1 do for dy = -1, 1 do
          if (dx ~= 0 or dy ~= 0) and not f.lit then
            local n = cell:getGridSquare(f.sq:getX() + dx, f.sq:getY() + dy, 0)
            if n and n:haveFire() then f.lit = true; f.first = t end
          end
        end end
      end
    end
  end
  local lit = 0
  for _, f in ipairs(fires) do if f.lit then lit = lit + 1 end end
  ctx.emit({kind = "g2_rain", rain = lv, n = #fires, spread = lit})
  clearfires(group)
end
setrain(0)
do
  -- rain starting at tick 40 and at tick 80 of the fire
  for _, startat in ipairs({40, 80}) do
    local group = take(25)
    local fires = {}
    for _, sq in ipairs(group) do startfire(sq, 100, 500); fires[#fires + 1] = {sq = sq, lit = false, first = -1} end
    for t = 1, 200 do
      if t == startat then precip:setEnableAdmin(true); precip:setAdminValue(0.5) end
      ctx.tick(1)
      for _, f in ipairs(fires) do
        if not f.lit then
          for dx = -1, 1 do for dy = -1, 1 do
            if (dx ~= 0 or dy ~= 0) and not f.lit then
              local n = cell:getGridSquare(f.sq:getX() + dx, f.sq:getY() + dy, 0)
              if n and n:haveFire() then f.lit = true; f.first = t end
            end
          end end
        end
      end
    end
    local lit, early = 0, 0
    for _, f in ipairs(fires) do if f.lit then lit = lit + 1; if f.first < startat then early = early + 1 end end end
    ctx.emit({kind = "g2_rain_mid", startat = startat, n = #fires, spread = lit, before_rain = early})
    setrain(0)
    clearfires(group)
  end
end

-- G3: the vegetation flag, by several spellings
do
  local tried = {}
  for i, sq in ipairs(naturals) do
    local n = sq:getObjects():size()
    if n == 2 and #tried < 30 then
      local o = sq:getObjects():get(1)
      local row = {kind = "g3_flag", i = i, spr = spr and spr(o) or tostring(o:getSprite():getName()), cls = tostring(o:getObjectName())}
      pcall(function() row.is_str = tostring(o:getSprite():getProperties():Is("vegitation")) end)
      pcall(function() row.is_flag = tostring(o:getSprite():getProperties():Is(IsoFlagType.vegitation)) end)
      pcall(function() row.is_flag2 = tostring(o:getSprite():getProperties():Is(IsoFlagType.getByString("vegitation"))) end)
      pcall(function() row.hidden = tostring(o:isHidden()) end)
      pcall(function() row.alpha = tostring(o:getAlpha()) end)
      pcall(function() row.sprite_now = tostring(o:getSprite():getName()) end)
      startfire(sq, 100, 500)
      local r = readfire(sq) or {}
      row.energy = r.energy or -1
      killfire(sq)
      tried[#tried + 1] = row
      ctx.emit(row)
    end
  end
  ctx.tick(3)
end

-- G4: street group with FireSpread off, and with it on again at energy 100 (offset 80 gives 20)
do
  local a, b, c = {}, {}, {}
  for i, s in ipairs(streets) do if i % 3 == 0 then a[#a + 1] = s elseif i % 3 == 1 then b[#b + 1] = s else c[#c + 1] = s end end
  local function run(tag, group, a1)
    local fires = {}
    for _, sq in ipairs(group) do startfire(sq, a1, 500); local r = readfire(sq) or {}; fires[#fires + 1] = {sq = sq, lit = false, first = -1, e0 = r.energy or -1} end
    for t = 1, 200 do
      ctx.tick(1)
      for _, f in ipairs(fires) do
        if not f.lit then
          for dx = -2, 2 do for dy = -2, 2 do
            if (dx ~= 0 or dy ~= 0) and not f.lit then
              local n = cell:getGridSquare(f.sq:getX() + dx, f.sq:getY() + dy, 0)
              if n and n:haveFire() then f.lit = true; f.first = t end
            end
          end end
        end
      end
    end
    local lit = 0
    for _, f in ipairs(fires) do if f.lit then lit = lit + 1 end end
    ctx.emit({kind = "g4", tag = tag, a1 = a1, n = #fires, spread = lit, e0 = fires[1] and fires[1].e0 or -1})
    clearfires(group)
  end
  opt("FireSpread", false); run("street_nospread_200", a, 200); opt("FireSpread", true)
  run("street_dry_100", b, 100)
  run("street_dry_300", c, 300)
end
