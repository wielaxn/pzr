-- M4: how a deep-wound time set from a script changes over the character's updates.
local ctx = ...
local gt = getGameTime()
gt:setMultiplier(1.0); gt:setMultiplier(4.5 / gt:getMultiplier())
local bot = ctx.player()
for _, v in ipairs({0.5, 1, 2, 5, 10}) do
  local q = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + 3, bot:getY(), 0)
  local bp = q:getBodyDamage():getBodyPart(BodyPartType.UpperLeg_L)
  bp:setDeepWoundTime(v)
  local row = {v = v, t0 = bp:getDeepWoundTime()}
  for i = 1, 4 do q:update(); row["t" .. i] = bp:getDeepWoundTime(); row["deep" .. i] = tostring(bp:deepWounded()) end
  ctx.emit(row)
end
for _, v in ipairs({1, 5}) do
  local q = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + 3, bot:getY(), 0)
  local bp = q:getBodyDamage():getBodyPart(BodyPartType.UpperLeg_L)
  bp:setScratchTime(v); bp:setCutTime(v); bp:setBurnTime(v); bp:setBiteTime(v)
  local row = {tag = "others", v = v}
  for i = 1, 3 do q:update(); row["s" .. i] = bp:getScratchTime(); row["c" .. i] = bp:getCutTime(); row["b" .. i] = bp:getBurnTime(); row["bite" .. i] = bp:getBiteTime() end
  ctx.emit(row)
end
