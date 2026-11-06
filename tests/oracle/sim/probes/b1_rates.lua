local ctx = ...
local gt = getGameTime()
local p0 = ctx.player()
local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0)
local st = p:getStats()
local S = {"HUNGER","THIRST","FATIGUE","STRESS","ENDURANCE","BOREDOM","IDLENESS","UNHAPPINESS","MORALE","SANITY"}
local function snapshot() local t = {} for _, n in ipairs(S) do t[n] = st:get(CharacterStat[n]) end return t end
local function reset() p:getStats():resetStats() end
set_m = function(m) gt:setMultiplier(1.0) gt:setMultiplier(m / gt:getMultiplier()) end
set_m(4)
ctx.emit({tag = "env", m = gt:getMultiplier(), dmpd = gt:getDeltaMinutesPerDay(), room = tostring(p:getCurrentSquare() and p:getCurrentSquare():isInARoom()), outside = tostring(p:getCurrentSquare() and p:getCurrentSquare():isOutside()),
  fluids = p:getBodyDamage():getThermoregulator():getFluidsMultiplier(), fatigueMult = p:getBodyDamage():getThermoregulator():getFatigueMultiplier(), idle_sq = p:getIdleSquareTime()})
local function step(label, setup)
  reset() setup()
  local before = snapshot()
  set_m(4)
  p:update()
  local after = snapshot()
  local d = {}
  for _, n in ipairs(S) do d[n] = after[n] - before[n] end
  ctx.emit({tag = label, before = before, delta = d, m = gt:getMultiplier()})
end
step("rest", function() end)
step("H=0.5", function() st:set(CharacterStat.HUNGER, 0.5) end)
step("H=0.9", function() st:set(CharacterStat.HUNGER, 0.9) end)
step("T=0.5", function() st:set(CharacterStat.THIRST, 0.5) end)
step("F=0.5", function() st:set(CharacterStat.FATIGUE, 0.5) end)
step("E=0.5", function() st:set(CharacterStat.ENDURANCE, 0.5) end)
step("E=0.5 F=0.5", function() st:set(CharacterStat.ENDURANCE, 0.5) st:set(CharacterStat.FATIGUE, 0.5) end)
step("S=0.5", function() st:set(CharacterStat.STRESS, 0.5) end)
step("B=50", function() st:set(CharacterStat.BOREDOM, 50) end)
step("I=0.5 B=10", function() st:set(CharacterStat.IDLENESS, 0.5) st:set(CharacterStat.BOREDOM, 10) end)
step("hearty", function() p:getCharacterTraits():add(CharacterTrait.HEARTY_APPETITE) st:set(CharacterStat.HUNGER, 0.5) end)
p:getCharacterTraits():remove(CharacterTrait.HEARTY_APPETITE)
step("light eater", function() p:getCharacterTraits():add(CharacterTrait.LIGHT_EATER) st:set(CharacterStat.HUNGER, 0.5) end)
p:getCharacterTraits():remove(CharacterTrait.LIGHT_EATER)
step("high thirst", function() p:getCharacterTraits():add(CharacterTrait.HIGH_THIRST) end)
p:getCharacterTraits():remove(CharacterTrait.HIGH_THIRST)
step("low thirst", function() p:getCharacterTraits():add(CharacterTrait.LOW_THIRST) end)
p:getCharacterTraits():remove(CharacterTrait.LOW_THIRST)
step("needs less sleep", function() p:getCharacterTraits():add(CharacterTrait.NEEDS_LESS_SLEEP) end)
p:getCharacterTraits():remove(CharacterTrait.NEEDS_LESS_SLEEP)
step("needs more sleep", function() p:getCharacterTraits():add(CharacterTrait.NEEDS_MORE_SLEEP) end)
p:getCharacterTraits():remove(CharacterTrait.NEEDS_MORE_SLEEP)
-- moodle levels via the moodles update
local ml = p:getMoodles()
ctx.emit({tag = "moodles", level_hungry = ml:getMoodleLevel(MoodleType.HUNGRY)})
