-- M5: which edges between neighbouring squares block walking, and which features each blocked or open edge has (counts by feature combination).
local ctx = ...
local bot = ctx.player()
local cx, cy = math.floor(bot:getX()), math.floor(bot:getY())
local cell = getCell()
local DIRS = {{1, 0, "E"}, {0, 1, "S"}, {-1, 0, "W"}, {0, -1, "N"}}
local R = 45
local counts = {}
local function b(v) return v and 1 or 0 end
local function safe(fn, ...) local ok, v = pcall(fn, ...) if ok then return v end return "err" end
local n = 0
for x = cx - R, cx + R do
  for y = cy - R, cy + R do
    local a = cell:getGridSquare(x, y, 0)
    if a then
      for _, d in ipairs(DIRS) do
        local c = cell:getGridSquare(x + d[1], y + d[2], 0)
        if c then
          n = n + 1
          local key = table.concat({
            "blocked=" .. b(safe(function() return a:isBlockedTo(c) end)),
            "solidA=" .. b(a:isSolid()), "solidB=" .. b(c:isSolid()),
            "wallTo=" .. b(safe(function() return a:isWallTo(c) end)),
            "windowTo=" .. b(safe(function() return a:isWindowTo(c) end)),
            "doorTo=" .. b(safe(function() return a:isDoorTo(c) end)),
            "doorBlockedTo=" .. b(safe(function() return a:isDoorBlockedTo(c) end)),
            "hopTo=" .. b(safe(function() return a:isHoppableTo(c) end)),
            "freeB=" .. b(c:isFree(false)),
            "stairsA=" .. b(a:HasStairs()), "stairsB=" .. b(c:HasStairs()),
            "canReach=" .. b(safe(function() return a:canReachTo(c) end)),
          }, " ")
          counts[key] = (counts[key] or 0) + 1
        end
      end
      if n % 4000 == 0 and ctx.ms() % 7 == 0 then ctx.tick(1) end
    end
  end
end
local keys = {}
for k in pairs(counts) do keys[#keys + 1] = k end
table.sort(keys)
for _, k in ipairs(keys) do ctx.emit({combo = k, n = counts[k]}) end
ctx.emit({tag = "total_edges", n = n})
