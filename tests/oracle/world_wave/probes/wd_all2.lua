-- shared helpers of the door / window / container probes (first file of every session; the others are joined after it, each in its own do-block)
local ctx = ...
local cell = getCell()
local gt = getGameTime()
local so = getSandboxOptions()
local bot = ctx.player()
local px, py = math.floor(bot:getX()), math.floor(bot:getY())
-- safe call of a method by name: returns the value, or "ERR" and the message
local function g(o, name, ...)
  if o == nil then return "NIL" end
  local args = {...}
  local ok, v = pcall(function() return o[name](o, unpack(args)) end)
  if ok then
    if type(v) == "number" or type(v) == "boolean" or type(v) == "string" or v == nil then return v end
    return tostring(v)
  end
  return "ERR:" .. tostring(v)
end
-- the largest clear outdoor block (floor only, outside, no room, no tree) within 70 squares of the bot, by dynamic programming over a grid of squares
local function clean(x, y)
  local s = cell:getGridSquare(x, y, 0)
  return s ~= nil and s:isFree(false) and s:getObjects():size() <= 1 and s:getRoom() == nil and s:isOutside() and not s:HasTree()
end
ctx.tick(150)
local R = 70
local best, bx0, by0 = 0, nil, nil
local prev = {}
for yy = -R, R do
  local cur = {}
  for xx = -R, R do
    if clean(px + xx, py + yy) then
      local v = 1 + math.min(prev[xx - 1] or 0, prev[xx] or 0, cur[xx - 1] or 0)
      cur[xx] = v
      if v > best then best, bx0, by0 = v, px + xx - v + 1, py + yy - v + 1 end
    else cur[xx] = 0 end
  end
  prev = cur
end
local OX, OY, SIZE = bx0, by0, best
ctx.emit({kind = "lib", ox = OX or -1, oy = OY or -1, size = SIZE or 0, bot = px .. "," .. py})
local function at(x, y) return cell:getGridSquare(OX + x, OY + y, 0) end
local added = {}
local function track(s, o) added[#added + 1] = {s, o}; return o end
local function clearall()
  -- remove everything above the floor on every square of the block (the block was clean: floor only), barricades and curtains included
  for x = -1, math.min(SIZE, 14) do for y = -1, math.min(SIZE, 14) do
    local s = cell:getGridSquare(OX + x, OY + y, 0)
    if s then
      local objs = s:getObjects()
      for i = objs:size() - 1, 1, -1 do pcall(function() s:transmitRemoveItemFromSquare(objs:get(i)) end) end
      pcall(function() s:RecalcAllWithNeighbours(true) end)
    end
  end end
  added = {}
end
local DOORN, DOORW = "fixtures_doors_01_1", "fixtures_doors_01_0"
local WINN, WINW = "fixtures_windows_01_1", "fixtures_windows_01_0"
local WALLN, WALLW = "walls_exterior_wooden_01_25", "walls_exterior_wooden_01_24"
local function addDoor(x, y, north, sprite)
  local s = at(x, y)
  local d = IsoDoor.new(cell, s, getSprite(sprite or (north and DOORN or DOORW)), north)
  s:AddSpecialObject(d); track(s, d); s:RecalcAllWithNeighbours(true)
  return d, s
end
local function addWindow(x, y, north, sprite)
  local s = at(x, y)
  local w = IsoWindow.new(cell, s, getSprite(sprite or (north and WINN or WINW)), north)
  s:AddSpecialObject(w); track(s, w); s:RecalcAllWithNeighbours(true)
  return w, s
end
local function addWall(x, y, north)
  local s = at(x, y)
  local w = IsoThumpable.new(cell, s, north and WALLN or WALLW, north, {})
  w:setCanBarricade(false)
  s:AddSpecialObject(w); track(s, w); s:RecalcAllWithNeighbours(true)
  return w, s
end
local function newchar(x, y)
  local p = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), OX + x, OY + y, 0)
  p:setX(OX + x + 0.5); p:setY(OY + y + 0.5); p:setZ(0)
  return p
end
local function killchar(p) pcall(function() p:removeFromWorld(); p:removeFromSquare() end) end
local LOSNAME = {}
local function los(x0, y0, x1, y1, ignoreDoors)
  local ok, r = pcall(function() return LosUtil.lineClear(cell, OX + x0, OY + y0, 0, OX + x1, OY + y1, 0, ignoreDoors or false) end)
  return ok and tostring(r) or ("ERR:" .. tostring(r))
end
-- a zombie standing in the middle of square (x, y) of the block, or nil: tries the forms of the spawn call in turn
local function spawnzombie(x, y)
  local forms = {
    function() return addZombiesInOutfit(OX + x + 0.5, OY + y + 0.5, 0, 1, "", 50, false, false, false, false, false, false, 1.0) end,
    function() return addZombiesInOutfit(OX + x, OY + y, 0, 1, "Generic01", 0, false, false, false, false, false, false, 1.0) end,
    function() return addZombiesInOutfit(OX + x + 0.5, OY + y + 0.5, 0, 1, "Generic01", 50, false, false, false, false, false, false, 1.0) end,
  }
  for _, f in ipairs(forms) do
    local ok, list = pcall(f)
    if ok and list and list:size() > 0 then
      local z = list:get(0)
      z:setX(OX + x + 0.5); z:setY(OY + y + 0.5); z:setZ(0)
      return z
    end
  end
  return nil
end
-- path length asked of the native path finder: kind "zombie" or "player"; returns result text and length (-1 if none)
local function pathlen(kind, sx, sy, tx, ty)
  local actor
  if kind == "player" then actor = newchar(sx, sy)
  else
    actor = spawnzombie(sx, sy)
  end
  if not actor then return "noactor", -1, 0 end
  local pf = actor:getPathFindBehavior2()
  pf:reset(); pf:pathToLocation(OX + tx, OY + ty, 0)
  local res, ticks = "Timeout", 0
  for t = 1, 60 do
    ctx.tick(1); ticks = t
    local ok, r = pcall(function() return pf:update() end)
    local name = ok and tostring(r) or ("err " .. tostring(r))
    if name ~= "Working" then res = name; break end
    local has = false
    pcall(function() has = actor:getPath2() ~= nil end)
    if has and t > 2 then res = "HasPath"; break end
  end
  local len = -1
  pcall(function() len = pf:getPathLength() end)
  if actor.removeFromWorld then killchar(actor) end
  return res, len, ticks
end
local function emit(t) ctx.emit(t) end

-- wd2: does ToggleDoor depend on where the character stands, on the time since the door was placed, on which leaf. Runs after the doors library (wd_all prefix).
do
  local function trial(tag, doorsprite, y, cx, cy, wait)
    local ch = newchar(cx, cy)
    local d = addDoor(3, y, false, doorsprite)
    d:setLocked(false)
    if wait > 0 then ctx.tick(wait) end
    local before = g(d, "isOpen")
    g(d, "ToggleDoor", ch)
    ctx.tick(1)
    local after = g(d, "isOpen")
    emit({kind = "wd2", tag = tag, y = y, cx = cx, cy = cy, wait = wait, before = before, after = after, ok = (before ~= after)})
    killchar(ch)
    clearall()
  end
  -- plain single door: character beside it, 1 to 6 squares east, wait 0 and 2
  for _, dist in ipairs({1, 2, 4, 6}) do
    for _, wait in ipairs({0, 2}) do
      for rep = 1, 5 do trial("single_d" .. dist, nil, 5, 3 + dist, 5, wait) end
    end
  end
  -- the leaves of a double door: north leaf, south leaf, character at the leaf's own row
  for _, leaf in ipairs({{"fixtures_doors_fences_01_104", 3}, {"fixtures_doors_fences_01_105", 4}}) do
    for rep = 1, 8 do trial("double_" .. leaf[2], leaf[1], leaf[2], 5, leaf[2], 2) end
  end
  -- the same door, toggled twice in a row with a rest of 0, 1, 3, 10 updates
  for _, rest in ipairs({0, 1, 3, 10}) do
    for rep = 1, 5 do
      local ch = newchar(5, 5)
      local d = addDoor(3, 5, false)
      d:setLocked(false)
      ctx.tick(2)
      g(d, "ToggleDoor", ch)
      if rest > 0 then ctx.tick(rest) end
      local mid = g(d, "isOpen")
      g(d, "ToggleDoor", ch)
      ctx.tick(1)
      emit({kind = "wd2_twice", rest = rest, mid = mid, after = g(d, "isOpen")})
      killchar(ch)
      clearall()
    end
  end
end
