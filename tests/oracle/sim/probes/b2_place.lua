local ctx = ...
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return v end
local p0 = ctx.player()
local cell = getCell()
local cx, cy = math.floor(p0:getX()), math.floor(p0:getY())
ctx.emit({tag = "bot", x = p0:getX(), y = p0:getY(), z = p0:getZ()})
local indoor, outdoor
for r = 1, 30 do
  for dx = -r, r do for dy = -r, r do
    if math.max(math.abs(dx), math.abs(dy)) == r then
      local sq = cell:getGridSquare(cx + dx, cy + dy, 0)
      if sq and sq:isFree(false) then
        if sq:isInARoom() and not indoor then indoor = sq end
        if sq:isOutside() and not sq:isInARoom() and not outdoor then outdoor = sq end
      end
    end
  end end
  if indoor and outdoor then break end
end
ctx.emit({tag = "spots", indoor = indoor and (indoor:getX() .. "," .. indoor:getY()) or "none", outdoor = outdoor and (outdoor:getX() .. "," .. outdoor:getY()) or "none"})
try("server option SleepNeeded", function() local o = getServerOptions():getOptionByName("SleepNeeded") return tostring(o) .. " " .. tostring(o:getValue()) end)
try("set SleepNeeded true", function() getServerOptions():getOptionByName("SleepNeeded"):setValue(true) getServerOptions():getOptionByName("SleepAllowed"):setValue(true) return getServerOptions():getBoolean("SleepNeeded") end)
for _, spot in ipairs({{"indoor", indoor}, {"outdoor", outdoor}}) do
  if spot[2] then
    local p = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), spot[2]:getX() + 0.5, spot[2]:getY() + 0.5, 0)
    local st = p:getStats()
    st:set(CharacterStat.FATIGUE, 0.5) st:set(CharacterStat.BOREDOM, 50) st:set(CharacterStat.IDLENESS, 0.5)
    set_m = nil
    local gt = getGameTime() gt:setMultiplier(1.0) gt:setMultiplier(4 / gt:getMultiplier())
    p:update()
    ctx.emit({tag = spot[1], room = tostring(p:getCurrentSquare():isInARoom()), outside = tostring(p:getCurrentSquare():isOutside()), F = st:get(CharacterStat.FATIGUE), B = st:get(CharacterStat.BOREDOM), I = st:get(CharacterStat.IDLENESS), E = st:get(CharacterStat.ENDURANCE)})
    st:set(CharacterStat.ENDURANCE, 0.5)
    p:update()
    ctx.emit({tag = spot[1] .. " E", E = st:get(CharacterStat.ENDURANCE), moving = tostring(p:isPlayerMoving()), sitting = tostring(p:isSitting())})
  end
end
