-- C4: how much control the script has over time step, rolls and the player
local ctx = ...
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = tostring(v)})
  return ok, v
end
local gt = getGameTime()
local p0 = ctx.player()
-- multiplier readings across consecutive updates
for i = 1, 5 do
  ctx.emit({tag = "mult", tick = ctx.ticks(), m = gt:getMultiplier(), tf = gt:getThirtyFPSMultiplier(), true_m = gt:getTrueMultiplier(), td = gt:getTimeDelta(), dmpd = gt:getDeltaMinutesPerDay()})
  ctx.tick(1)
end
-- inside one resume the multiplier is constant: set it and read it back
local before = gt:getMultiplier()
gt:setMultiplier(2.0)
ctx.emit({tag = "setMultiplier(2)", before = before, after = gt:getMultiplier()})
gt:setMultiplier(1.0)
-- a Lua-created player at the bot's square, synchronous updates
local desc = SurvivorFactory.CreateSurvivor()
local q = IsoPlayer.new(getCell(), desc, p0:getX() + 3, p0:getY(), 0)
local st = q:getStats()
local function row(tag) ctx.emit({tag = tag, H = st:get(CharacterStat.HUNGER), T = st:get(CharacterStat.THIRST), F = st:get(CharacterStat.FATIGUE), B = st:get(CharacterStat.BOREDOM), m = gt:getMultiplier(), tod = gt:getTimeOfDay()}) end
row("q0")
q:update(); row("q after 1 update")
gt:setMultiplier(2.0)
q:update(); row("q after 1 update at setMultiplier(2)")
gt:setMultiplier(1.0)
q:update(); row("q after 1 update at setMultiplier(1)")
-- advance the clock ourselves
local t0 = gt:getTimeOfDay()
gt:update(false)
ctx.emit({tag = "gt:update advanced", dtod = gt:getTimeOfDay() - t0, m = gt:getMultiplier()})
-- set clock fields
gt:setNightsSurvived(3); gt:setTimeOfDay(13.5)
ctx.emit({tag = "clock set", age = gt:getWorldAgeHours(), tod = gt:getTimeOfDay(), hour = gt:getHour(), minutes = gt:getMinutes(), nights = gt:getNightsSurvived()})
-- moodles
try("moodles", function() return tostring(q:getMoodles()) end)
st:set(CharacterStat.HUNGER, 0.7)
q:update()
try("hungry level after update", function() return q:getMoodles():getMoodleLevel(MoodleType.HUNGRY) end)
try("MoodleType.HUNGRY", function() return tostring(MoodleType.HUNGRY) end)
-- shipped Lua sees an overridden ZombRand
local orig = ZombRand
ZombRand = function() return 0 end
try("override seen via loadstring", function() return loadstring("return ZombRand(1000)")() end)
local fnName
for k, v in pairs(_G) do
  if type(v) == "function" and (k == "getRandomBandageItem" or k == "ZombRandBetween") then fnName = k end
end
ZombRand = orig
-- Java roll consumers cannot be forced: sample a Java-side roll through an item that rolls on creation
local counts = {}
for i = 1, 400 do
  local c = instanceItem("Base.Apple")
  local k = tostring(c:getAge())
  counts[k] = (counts[k] or 0) + 1
end
local n = 0 for _ in pairs(counts) do n = n + 1 end
ctx.emit({tag = "apple age distinct values over 400", n = n})
ctx.emit({tag = "done"})
