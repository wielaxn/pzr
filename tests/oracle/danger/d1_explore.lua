-- DANGER-PROBE-1 exploration (server, joined after tests/oracle/injury/probes/lib.lua): what the direct call, the side test and the attackers count answer.
setm(4.5)
local function g(o, n, ...)
  local a = {...}
  local ok, v = pcall(function() return o[n](o, unpack(a)) end)
  if ok then return v end
  return "E:" .. tostring(v):sub(1, 80)
end
local p = newp()
local bd = p:getBodyDamage()
local z = IsoZombie.new(getCell())
z:setZ(0)
local px, py = p:getX(), p:getY()
local function place(dx, dy) z:setX(px + dx); z:setY(py + dy) end
local function face(dx, dy) p:setForwardDirection(Vector2.new(dx, dy)) end
-- eight directions of the zombie round a player facing +x
face(1, 0)
local fwd = p:getForwardDirection()
ctx.emit({kind = "fwd", x = fwd:getX(), y = fwd:getY()})
for i = 0, 7 do
  local a = i * math.pi / 4
  place(1.5 * math.cos(a), 1.5 * math.sin(a))
  ctx.emit({kind = "side", dir = i, deg = i * 45, side = tostring(g(p, "testDotSide", z)), att = tostring(g(p, "getSurroundingAttackingZombies"))})
end
-- the method list that exists
for _, n in ipairs({"getMeleeCombatMod", "getWeaponLevel", "isDeathDragDown", "getHitReaction", "getAttackedBy", "getSlowFactor", "getSlowTimer", "isGodMod", "getSurroundingAttackingZombies", "testDotSide"}) do
  ctx.emit({kind = "m", n = n, v = tostring(g(p, n))})
end
place(1.5, 0); face(-1, 0)
bd:RestoreToFullHealth()
for k = 1, 5 do
  bd:RestoreToFullHealth()
  local ok, e = pcall(function() bd:AddRandomDamageFromZombie(z, "Bite", -1) end)
  local row = {kind = "call", ok = ok, e = tostring(e):sub(1, 100), overall = bd:getOverallBodyHealth(), health = bd:getHealth(), pain = stat(p, "PAIN")}
  for i = 0, 16 do
    local bp = bd:getBodyPart(BodyPartType.FromIndex(i))
    if bp:bitten() or bp:isCut() or bp:scratched() or bp:getHealth() < 100 then row["p" .. i] = string.format("%s:%s%s%s:%.3f", PARTS[i + 1], bp:bitten() and "b" or "", bp:isCut() and "c" or "", bp:scratched() and "s" or "", bp:getHealth()) end
  end
  ctx.emit(row)
end
-- crawler and mask handles
ctx.emit({kind = "crawl", isCrawling = tostring(g(z, "isCrawling")), setCrawler = tostring(g(z, "setCrawler", true)), after = tostring(g(z, "isCrawling")), fallOnFront = tostring(g(z, "isFallOnFront")), onfloor = tostring(g(z, "isOnFloor"))})
ctx.emit({kind = "worn", n = tostring(g(z, "getWornItems")), getInv = tostring(g(z, "getInventory")), cannotBite = tostring(g(z, "isCanBite")), mask = tostring(g(z, "hasMask")), teeth = tostring(g(z, "isUseless"))})
local item = instanceItem("Base.Hat_DustMask")
ctx.emit({kind = "mask_item", item = tostring(item), loc = tostring(g(item, "getBodyLocation")), type = tostring(g(item, "getType"))})
ctx.emit({kind = "mask_wear", setWorn = tostring(g(z, "setWornItem", item:getBodyLocation(), item)), worn = tostring(g(g(z, "getWornItems"), "size"))})
ctx.emit({kind = "end"})
