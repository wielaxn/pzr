-- an27: three ways to kill an animal and everything that then lies on the squares around it (static, moving, world inventory objects and plain objects).
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({tag = "try", label = label, ok = ok, v = tostring(v):sub(1, 150)}) return ok and v or nil end
local ways = {"health0", "kill", "die"}
local vs = {}
for i, w in ipairs(ways) do vs[i] = {w = w, a = A.add(cell, "cow", bx + 6 * i, by + 160)} end
ctx.tick(5)
for _, e in ipairs(vs) do e.x = math.floor(e.a:getX()) e.y = math.floor(e.a:getY()) end
try("health0", function() vs[1].a:setHealth(0) end)
try("kill", function() vs[2].a:Kill(p) end)
try("die", function() vs[3].a:die() end)
local function scan(label)
  for _, e in ipairs(vs) do
    local found = {}
    for dx = -4, 4 do for dy = -4, 4 do
      local sq = cell:getGridSquare(e.x + dx, e.y + dy, 0)
      if sq then
        local function add(kind, l) for i = 0, l:size() - 1 do found[#found + 1] = kind .. ":" .. tostring(l:get(i)):sub(1, 50) end end
        pcall(function() add("static", sq:getStaticMovingObjects()) end)
        pcall(function() add("moving", sq:getMovingObjects()) end)
        pcall(function() add("world", sq:getWorldObjects()) end)
        pcall(function() local o = sq:getObjects() for i = 0, o:size() - 1 do local t = tostring(o:get(i)) if not t:find("IsoObject") then found[#found + 1] = "obj:" .. t:sub(1, 50) end end end)
        pcall(function() local d = sq:getDeadBody() if d then found[#found + 1] = "dead:" .. tostring(d):sub(1, 50) end end)
      end
    end end
    local alive, dead = "?", "?"
    pcall(function() alive = e.a:isAlive() dead = e.a:isDead() end)
    ctx.emit({tag = "scan", label = label, way = e.w, alive = alive, dead = dead, n = #found, found = found})
  end
end
scan("after")
ctx.tick(20) scan("+20")
A.hours(ctx, 1, 3) scan("+1h")
A.hours(ctx, 1, 3) scan("+2h")
ctx.emit({tag = "done"})
