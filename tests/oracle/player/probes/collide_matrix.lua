-- Collision matrix of the squares (spec/sim/player-collision.md PK2, PK5): for every square of two 22 x 22 areas and each of its 8 neighbours on the same level, the
-- result of the square's collision query (CalculateCollide with no vision/pathfind flags: the query the player's step test reads), the reachability query isBlockedTo
-- for the side neighbours, and for the diagonal neighbours the four queries around the 2 x 2 block. One line per (square, neighbour).
local ctx = ...
local bot = ctx.player()
local cell = getCell()
local function b(v) return v and 1 or 0 end
local function safe(fn, ...) local ok, v = pcall(fn, ...) if ok then return v end return "err" end
local function coll(a, c) if a == nil or c == nil then return "nil" end return b(safe(function() return a:CalculateCollide(c, false, false, false) end) == true) end
local function area(tag, x0, y0, w, h)
  local n = 0
  for x = x0, x0 + w - 1 do
    for y = y0, y0 + h - 1 do
      local a = cell:getGridSquare(x, y, 0)
      if a then
        for dx = -1, 1 do
          for dy = -1, 1 do
            if dx ~= 0 or dy ~= 0 then
              local c = cell:getGridSquare(x + dx, y + dy, 0)
              if c then
                local r = {t = tag, x = x, y = y, dx = dx, dy = dy, coll = coll(a, c), solidC = b(c:isSolid()), freeC = b(c:isFree(false)), freeA = b(a:isFree(false))}
                if dx == 0 or dy == 0 then
                  r.blocked = b(safe(function() return a:isBlockedTo(c) end))
                else
                  local sa, sb = cell:getGridSquare(x, y + dy, 0), cell:getGridSquare(x + dx, y, 0)
                  r.aA, r.aB, r.cA, r.cB = coll(a, sa), coll(a, sb), coll(c, sa), coll(c, sb)
                  r.solidA, r.solidB = sa and b(sa:isSolid()) or "nil", sb and b(sb:isSolid()) or "nil"
                end
                ctx.emit(r)
                n = n + 1
                if n % 800 == 0 then ctx.tick(1) end
              end
            end
          end
        end
      end
    end
  end
  ctx.emit({tag = tag .. "_total", n = n})
end
local cx, cy = math.floor(bot:getX()), math.floor(bot:getY())
area("A", cx - 11, cy - 11, 22, 22)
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
