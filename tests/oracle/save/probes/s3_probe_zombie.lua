-- S3 exploration: how to get a zombie and a body on the stock dedicated server.
-- Run with --sandbox Zombies=3 (with the runner's default Zombies=6 addZombiesInOutfit returns an empty list).
local ctx = ...
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
local l = addZombiesInOutfit(bx + 3, by + 4, 0, 3, "Police", 50, false, false, false, false, false, false, 1.0)
ctx.emit({label = "spawned", n = l:size()})
local zs = {l:get(0), l:get(1), l:get(2)}
ctx.tick(5)
try("kill with Kill", function() zs[1]:Kill(p); return tostring(zs[1]:isDead()) end)
try("kill with health 0", function() zs[2]:setHealth(0); return tostring(zs[2]:isDead()) end)
ctx.tick(30)
local function statics()
  local n = 0
  for dx = -2, 14 do for dy = 0, 10 do local s = cell:getGridSquare(bx + dx, by + dy, 0); if s then n = n + s:getStaticMovingObjects():size() end end end
  return n
end
ctx.emit({label = "bodies after 30 updates (killed zombies stay zombies)", n = statics()})
try("IsoDeadBody.new", function() local b = IsoDeadBody.new(zs[3], false); zs[3]:removeFromWorld(); zs[3]:removeFromSquare(); return tostring(b) end)
ctx.tick(5)
ctx.emit({label = "bodies after IsoDeadBody.new", n = statics()})
ctx.emit({tag = "done"})
