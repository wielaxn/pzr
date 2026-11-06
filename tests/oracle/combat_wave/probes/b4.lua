-- Combat wave batch 4 (spec writer, oracle only): a new character's start values, sleeping, the noxious-smell moodle.
-- Run: python3 tools/oracle/sim.py --bot --script tests/oracle/combat_wave/probes/b4.lua --id combatw_b4 --port 27658
local ctx = ...
local bot = ctx.player()
local cell = getCell()
local function row(t) ctx.emit(t) end
local function try(label, fn) local ok, v = pcall(fn) if not ok then row({label = label, ok = false, err = tostring(v)}) end return ok, v end
local function g(o, n, ...) local a = {...} local ok, v = pcall(function() return o[n](o, unpack(a)) end) if ok then return v end return "E:" .. tostring(v):sub(1, 60) end
local gt = getGameTime()
local function sq()
  for r = 1, 30 do for dx = -r, r do for dy = -r, r do
    if math.max(math.abs(dx), math.abs(dy)) == r then
      local s = cell:getGridSquare(math.floor(bot:getX()) + dx, math.floor(bot:getY()) + dy, 0)
      if s and s:isFree(false) and s:isInARoom() then return s end
    end end end end
end
local spot = sq()
local function newPlayer() return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), spot:getX() + 0.5, spot:getY() + 0.5, 0) end
local S = CharacterStat
local function snap(P)
  local st = P:getStats()
  local m = P:getMoodles()
  return {endurance = st:get(S.ENDURANCE), fatigue = st:get(S.FATIGUE), hunger = st:get(S.HUNGER), thirst = st:get(S.THIRST), stress = st:get(S.STRESS), boredom = st:get(S.BOREDOM),
          unhappy = st:get(S.UNHAPPINESS), pain = st:get(S.PAIN), asleep = tostring(P:isAsleep()), tired = m:getMoodleLevel(MoodleType.TIRED), smell = m:getMoodleLevel(MoodleType.NOXIOUS_SMELL)}
end
try("D1", function()
  local P = newPlayer()
  row({s = "d1", step = "new", v = snap(P)})
  P:update()
  row({s = "d1", step = "u1", v = snap(P)})
  for i = 1, 4 do P:update() end
  row({s = "d1", step = "u5", v = snap(P)})
  for _, f in ipairs({0, 5, 10}) do
    local Q = newPlayer()
    Q:setPerkLevelDebug(Perks.Fitness, f)
    Q:update()
    row({s = "d1fit", fitness = f, endurance = Q:getStats():get(S.ENDURANCE), fitstat = Q:getStats():get(S.FITNESS)})
  end
end)
try("D4", function()
  getServerOptions():getOptionByName("SleepAllowed"):setValue(true)
  getServerOptions():getOptionByName("SleepNeeded"):setValue(true)
  gt:setMultiplier(gt:getMultiplier() / gt:getMultiplier() * 1.0)
  for _, fat in ipairs({0.2, 0.5, 0.9}) do
    for _, asleep in ipairs({false, true}) do
      local P = newPlayer()
      local st = P:getStats()
      st:set(S.FATIGUE, fat) st:set(S.ENDURANCE, 0.5) st:set(S.HUNGER, 0.3) st:set(S.THIRST, 0.3)
      P:setAsleep(asleep)
      P:update()
      local a = snap(P)
      for i = 1, 9 do P:update() end
      local b = snap(P)
      row({s = "d4", fatigue0 = fat, asleep = asleep, u1 = a, u10 = b, mult = gt:getMultiplier()})
    end
  end
end)
try("D5", function()
  -- the smell moodle with and without a corpse on the square
  local P = newPlayer()
  P:update()
  row({s = "d5", step = "base", smell = P:getMoodles():getMoodleLevel(MoodleType.NOXIOUS_SMELL)})
  for _, h in ipairs({"getCorpseSicknessDefense"}) do row({s = "d5", fn = h, v = g(P, h)}) end
end)
row({s = "b4_done"})
