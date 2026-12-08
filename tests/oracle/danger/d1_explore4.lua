-- DANGER-PROBE-1 exploration 4 (server): real zombies round a script-made player; can the attackers count be raised?
local function g(o, n, ...)
  local a = {...}
  local ok, v = pcall(function() return o[n](o, unpack(a)) end)
  if ok then return v end
  return "E:" .. tostring(v):sub(1, 80)
end
local cell = getCell()
local bx, by = math.floor(bot:getX()), math.floor(bot:getY())
local function clear(x0, y0, n)
  for x = x0 - 1, x0 + n do for y = y0 - 1, y0 + n do
    local s = cell:getGridSquare(x, y, 0)
    if not s or not s:isFree(false) or s:getRoom() ~= nil or not s:isOutside() or s:HasTree() then return false end
  end end
  return true
end
local ox, oy
for r = 0, 90, 2 do
  for dx = -r, r, 2 do for dy = -r, r, 2 do
    if not ox and (math.abs(dx) == r or math.abs(dy) == r) and clear(bx + dx, by + dy, 8) then ox, oy = bx + dx, by + dy end
  end end
  if ox then break end
end
ctx.emit({kind = "arena", ox = ox, oy = oy, bx = bx, by = by})
local p = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), ox + 5.5, oy + 5.5, 0)
local bd = p:getBodyDamage()
p:setForwardDirection(Vector2.new(1, 0))
local zs = {}
for i, d in ipairs({{-0.6, 0}, {-0.6, 0.3}, {-0.5, -0.3}}) do
  local list = addZombiesInOutfit(ox + 2, oy + 2 + i, 0, 1, "Generic01", 0, false, false, false, false, false, false, 1.0)
  local z = list and list:get(0)
  ctx.emit({kind = "mk", i = i, z = tostring(z), size = list and list:size()})
  if z then
    z:setX(p:getX() + d[1]) z:setY(p:getY() + d[2]) z:setZ(0)
    zs[#zs + 1] = z
  end
end
for i, z in ipairs(zs) do
  ctx.emit({kind = "z", i = i, st = tostring(g(z, "getCurrentStateName")), setTarget = tostring(g(z, "setTarget", p)), tg = tostring(g(z, "getTarget")), cs = tostring(g(z, "changeState", AttackState.instance())),
    st2 = tostring(g(z, "getCurrentStateName"))})
end
ctx.emit({kind = "att0", n = tostring(g(p, "getSurroundingAttackingZombies"))})
for k = 1, 6 do
  ctx.tick(1)
  local row = {kind = "att", k = k, n = tostring(g(p, "getSurroundingAttackingZombies"))}
  for i, z in ipairs(zs) do row["z" .. i] = tostring(g(z, "getCurrentStateName")) .. ":" .. string.format("%.2f,%.2f", z:getX() - p:getX(), z:getY() - p:getY()) end
  ctx.emit(row)
end
ctx.emit({kind = "end"})
