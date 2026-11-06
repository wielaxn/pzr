-- j10: why the shares of wound kinds from the zombie attack call changed from the first part to the later ones in probe j5 (same character, many calls)
setm(4.5)
local z = IsoZombie.new(getCell())
z:setX(bot:getX() + 4); z:setY(bot:getY()); z:setZ(0)
local function landed(bd)
  for i = 0, 16 do
    local bp = bd:getBodyPart(BodyPartType.FromIndex(i))
    local k
    if bp:bitten() then k = "bite" elseif bp:isCut() then k = "cut" elseif bp:scratched() then k = "scratch" elseif bp:isDeepWounded() then k = "deep" end
    if k then return i, k end
  end
  return -1, "none"
end
local function block(tag, p, partidx, N, nobreathe)
  local bd = p:getBodyDamage()
  local cnt, onpart = {}, 0
  for i = 1, N do
    if not nobreathe and i % 25 == 0 then breathe() end
    bd:RestoreToFullHealth()
    bd:AddRandomDamageFromZombie(z, "", partidx)
    local at, k = landed(bd)
    cnt[k] = (cnt[k] or 0) + 1
    if at == partidx then onpart = onpart + 1 end
  end
  local st = p:getStats()
  ctx.emit({kind = "blk", tag = tag, part = partidx, N = N, count = cnt, onpart = onpart, panic = stat(p, "PANIC"), stress = stat(p, "STRESS"), pain = stat(p, "PAIN"), endur = stat(p, "ENDURANCE"), fat = stat(p, "FATIGUE"), dmc = bd:getDamageModCount(), tsza = p:getTimeSinceZombieAttack(), hp = p:getHealth()})
end
-- A. one character, ten blocks of 300 on the torso
do
  local p = newp()
  for b = 1, 8 do block("same character, block " .. b, p, 6, 300) end
end
-- B. a fresh character for every block
for b = 1, 5 do block("fresh character " .. b, newp(), 6, 300) end
-- C. no server update between the calls
do
  local p = newp()
  for b = 1, 4 do block("no breathing, block " .. b, p, 6, 300, true) end
end
-- D. the character's statistics reset between blocks
do
  local p = newp()
  for b = 1, 4 do
    block("stats reset, block " .. b, p, 6, 300)
    pcall(function() p:getStats():reset() end)
  end
end
-- E. other parts on a fresh character
for _, idx in ipairs({0, 2, 8, 9, 13}) do block("fresh, part " .. idx, newp(), idx, 400) end
