-- t0: which statistics other than the seven base rates move in one update of the scenario player, and by how much (candidates
-- for the tunable-constants survey, spec/sim/tunable-constants.md). Exploration only; the cases are in tests/sim/cases/tunables.
local ctx = ...
local gt = getGameTime()
local p0 = ctx.player()
local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0)
local st = p:getStats()
getServerOptions():getOptionByName("SleepAllowed"):setValue(true)
getServerOptions():getOptionByName("SleepNeeded"):setValue(true)
local function set_m(m) gt:setMultiplier(1.0) gt:setMultiplier(m / gt:getMultiplier()) end
set_m(4.5)
local names = {}
local ok, all = pcall(function() return CharacterStat.values() end)
local list = {}
if ok and all then for i = 0, all:size() - 1 do list[#list + 1] = tostring(all:get(i)) end end
ctx.emit({tag = "stats", list = list})
local function probe(label, name, start, updates)
  p:getStats():resetStats()
  st:set(CharacterStat[name], start)
  local before = st:get(CharacterStat[name])
  for _ = 1, (updates or 1) do set_m(4.5) p:update() end
  ctx.emit({tag = label, stat = name, before = before, after = st:get(CharacterStat[name]), delta = st:get(CharacterStat[name]) - before})
end
probe("unhappiness-from-boredom", "UNHAPPINESS", 10, 1)
st:set(CharacterStat.BOREDOM, 80)
probe("unhappiness with boredom 80, 3 updates", "UNHAPPINESS", 10, 1)
p:getStats():resetStats()
st:set(CharacterStat.BOREDOM, 80) st:set(CharacterStat.UNHAPPINESS, 10)
for i = 1, 3 do set_m(4.5) p:update() end
ctx.emit({tag = "bored80x3", unh = st:get(CharacterStat.UNHAPPINESS), boredom = st:get(CharacterStat.BOREDOM), lvl = p:getMoodles():getMoodleLevel(MoodleType.BORED)})
probe("anger", "ANGER", 0.5, 1)
probe("poison", "POISON", 50, 1)
probe("food sickness", "FOOD_SICKNESS", 0.5, 1)
probe("sickness", "SICKNESS", 0.5, 1)
probe("endurance 0.5", "ENDURANCE", 0.5, 1)
probe("wetness", "WETNESS", 50, 1)
probe("idleness 0.5", "IDLENESS", 0.5, 1)
p:getStats():resetStats()
ctx.emit({tag = "bd", cold = p:getBodyDamage():getCatchACold(), wet = p:getBodyDamage():getWetness()})
p:getBodyDamage():setCatchACold(50)
set_m(4.5) p:update()
ctx.emit({tag = "cold after", cold = p:getBodyDamage():getCatchACold()})
ctx.emit({tag = "zg", hunger = ZomboidGlobals.HungerIncrease})
