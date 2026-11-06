-- fi1: fire on isolated outdoor squares: how long it lives, what the numbers on the fire object do, whether it spreads.
local ctx = ...
local cell = getCell()
local gt = getGameTime()
local bot = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind = "try", label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local px, py = math.floor(bot:getX()), math.floor(bot:getY())
local function floorname(sq)
  local f = sq:getFloor()
  if not f then return "nofloor" end
  local ok, n = pcall(function() return f:getSprite():getName() end)
  return ok and tostring(n) or "?"
end
local function objnames(sq)
  local t, objs = {}, sq:getObjects()
  for i = 0, objs:size() - 1 do
    local o = objs:get(i)
    local ok, n = pcall(function() return o:getSprite() and o:getSprite():getName() or "nosprite" end)
    t[#t + 1] = tostring(o:getObjectName()) .. ":" .. (ok and tostring(n) or "?")
  end
  return table.concat(t, "|")
end
local function emptyOutside(sq) return sq and sq:isOutside() and not sq:isInARoom() and sq:isFree(false) and sq:getObjects():size() <= 1 end
-- survey of floor kinds around
local kinds, picks = {}, {}
for r = 6, 50 do
  for dx = -r, r, 3 do for dy = -r, r, 3 do
    if math.max(math.abs(dx), math.abs(dy)) == r then
      local sq = cell:getGridSquare(px + dx, py + dy, 0)
      if emptyOutside(sq) then
        -- the 7 by 7 neighbourhood must be free of walls and objects so a spread is not blocked or fed
        local clean = true
        for ax = -2, 2 do for ay = -2, 2 do
          local n = cell:getGridSquare(sq:getX() + ax, sq:getY() + ay, 0)
          if not n or not n:isOutside() or n:getObjects():size() > 1 then clean = false end
        end end
        if clean then
          local fn = floorname(sq)
          local prefix = string.gsub(fn, "_%d+$", "")
          kinds[prefix] = (kinds[prefix] or 0) + 1
          if (picks[prefix] or 0) < 2 then
            picks[prefix] = (picks[prefix] or 0) + 1
            picks[#picks + 1] = {sq = sq, kind = prefix, floor = fn}
          end
        end
      end
    end
  end end
end
for k, v in pairs(kinds) do if type(k) == "string" then ctx.emit({kind = "floorkind", name = k, count = v}) end end
ctx.emit({kind = "picks", n = #picks})
-- API of the fire object
local sq0 = picks[1] and picks[1].sq
if sq0 then
  try("startfire5", function() IsoFireManager.StartFire(cell, sq0, true, 100, 500) return tostring(sq0:haveFire()) end)
  ctx.tick(2)
  local f = sq0:getFire()
  try("fire obj", function() return tostring(f) .. " life=" .. f:getLife() .. " energy=" .. f:getEnergy() .. " spreadDelay=" .. f:getSpreadDelay() .. " perm=" .. tostring(f:isPermanent()) .. " camp=" .. tostring(f:isCampfire()) .. " light=" .. f:getLightRadius() end)
  try("objs", function() return objnames(sq0) end)
end
-- the sweep: same terrain kind, different start arguments (energy, life)
local sweep = {{100, 500}, {50, 500}, {200, 500}, {100, 100}, {100, 1000}, {10, 500}, {100, 250}, {400, 2000}}
local fires = {}
for i, a in ipairs(sweep) do
  local p = picks[i]
  if p then
    local ok = pcall(function() IsoFireManager.StartFire(cell, p.sq, true, a[1], a[2]) end)
    fires[#fires + 1] = {sq = p.sq, tag = "sweep" .. i, a = a, kind = p.kind, floor = p.floor}
  end
end
-- one fire of each other kind with the stock arguments
for i = #sweep + 1, #picks do
  local p = picks[i]
  pcall(function() IsoFireManager.StartFire(cell, p.sq, true, 100, 500) end)
  fires[#fires + 1] = {sq = p.sq, tag = "kind" .. i, a = {100, 500}, kind = p.kind, floor = p.floor}
end
for _, f in ipairs(fires) do ctx.emit({kind = "fire_start", tag = f.tag, x = f.sq:getX(), y = f.sq:getY(), a1 = f.a[1], a2 = f.a[2], terrain = f.kind, floor = f.floor, objs = objnames(f.sq)}) end
local function around(sq, r)
  local c = 0
  for ax = -r, r do for ay = -r, r do
    local n = cell:getGridSquare(sq:getX() + ax, sq:getY() + ay, 0)
    if n and n:haveFire() then c = c + 1 end
  end end
  return c
end
local alive = #fires
for step = 0, 360 do
  if step % 2 == 0 then
    for _, f in ipairs(fires) do
      local fi = f.sq:getFire()
      local row = {kind = "fs", tag = f.tag, t = step * 5, near = around(f.sq, 2)}
      if fi then row.life = fi:getLife(); row.energy = fi:getEnergy(); row.delay = fi:getSpreadDelay() end
      if fi or row.near > 0 or not f.ended then ctx.emit(row) end
      if not fi and row.near == 0 then f.ended = true end
    end
  end
  ctx.tick(5)
end
