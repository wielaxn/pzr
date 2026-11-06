-- M7 (combat wave, movement): every edge between side-neighbouring squares of two small areas, one line each, with the square flags of both sides and the
-- queries of m5. An edge is listed once (the east and the south neighbour of each square). Areas: 22 x 22 squares centred on the bot, and the same around a
-- window/door-rich place found by the script (the squares with the most window and door flags in the loaded area).
local ctx = ...
local bot = ctx.player()
local cell = getCell()
local FLAGS = {"collideN","collideW","solid","solidtrans","windowN","windowW","doorN","doorW","DoorWallN","DoorWallW","HoppableN","HoppableW","TallHoppableN","TallHoppableW",
               "WallN","WallW","WallNW","WallSE","canPathN","canPathW","cutN","cutW","open","exterior","pushable","climbSheetN","climbSheetW","climbSheetS","climbSheetE","blocksight","tableN","tableW","HasRaindrop","vegitation","floorE","floorS","halfheight","solidfloor","trans"}
local function b(v) return v and 1 or 0 end
local function safe(fn, ...) local ok, v = pcall(fn, ...) if ok then return v end return "err" end
local function flagstr(sq)
  local t = {}
  for _, n in ipairs(FLAGS) do
    local f = IsoFlagType[n]
    if f ~= nil and safe(function() return sq:has(f) end) == true then t[#t + 1] = n end
  end
  return table.concat(t, ",")
end
local function propstr(sq)
  local ok, names = pcall(function() return sq:getProperties():getPropertyNames() end)
  if not ok or names == nil then return "" end
  local t = {}
  for i = 0, names:size() - 1 do t[#t + 1] = tostring(names:get(i)) end
  return table.concat(t, ",")
end
local function objstr(sq)
  local t = {}
  local objs = sq:getObjects()
  for i = 0, objs:size() - 1 do
    local o = objs:get(i)
    local nm = safe(function() return o:getSprite():getName() end)
    local ty = safe(function() return tostring(o:getType()) end)
    t[#t + 1] = tostring(ty) .. ":" .. tostring(nm)
  end
  return table.concat(t, ",")
end
local function area(tag, x0, y0, w, h)
  local n = 0
  for x = x0, x0 + w - 1 do
    for y = y0, y0 + h - 1 do
      local a = cell:getGridSquare(x, y, 0)
      if a then
        for _, d in ipairs({{1, 0, "E"}, {0, 1, "S"}}) do
          local c = cell:getGridSquare(x + d[1], y + d[2], 0)
          if c then
            n = n + 1
            ctx.emit({t = tag, x = x, y = y, d = d[3],
              blocked = b(safe(function() return a:isBlockedTo(c) end)), blockedBack = b(safe(function() return c:isBlockedTo(a) end)),
              wallTo = b(safe(function() return a:isWallTo(c) end)), windowTo = b(safe(function() return a:isWindowTo(c) end)),
              doorTo = b(safe(function() return a:isDoorTo(c) end)), doorBlockedTo = b(safe(function() return a:isDoorBlockedTo(c) end)),
              hopTo = b(safe(function() return a:isHoppableTo(c) end)), canReach = b(safe(function() return a:canReachTo(c) end)),
              freeA = b(a:isFree(false)), freeB = b(c:isFree(false)), solidA = b(a:isSolid()), solidB = b(c:isSolid()),
              fa = flagstr(a), fb = flagstr(c), oa = objstr(a), ob = objstr(c), pb = (not c:isFree(false) and not c:isSolid()) and propstr(c) or ""})
            if n % 600 == 0 then ctx.tick(1) end
          end
        end
      end
    end
  end
  ctx.emit({tag = tag .. "_total", n = n})
end
local cx, cy = math.floor(bot:getX()), math.floor(bot:getY())
area("A", cx - 11, cy - 11, 22, 22)
-- the 22 x 22 window of the loaded area with the most windows and doors
local best, bx, by = -1, cx, cy
for x = cx - 40, cx + 18, 4 do
  for y = cy - 40, cy + 18, 4 do
    local score = 0
    for dx = 0, 21, 2 do
      for dy = 0, 21, 2 do
        local sq = cell:getGridSquare(x + dx, y + dy, 0)
        if sq and (sq:has(IsoFlagType.windowN) or sq:has(IsoFlagType.windowW) or sq:has(IsoFlagType.doorN) or sq:has(IsoFlagType.doorW)) then score = score + 1 end
      end
    end
    if score > best then best, bx, by = score, x, y end
  end
end
ctx.emit({t = "pick", x = bx, y = by, score = best})
area("B", bx, by, 22, 22)
