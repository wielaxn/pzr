-- s12: the character's exercise object (Fitness part of the body): can a script drive repetitions, and what do they give
local ctx = ...
local p0 = ctx.player()
local function newp() return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0) end
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
local names = {}
if type(FitnessExercises) == "table" then
  for k, v in pairs(FitnessExercises) do names[#names + 1] = tostring(k) .. ":" .. type(v) end
  table.sort(names)
  ctx.emit({label = "FitnessExercises keys", v = table.concat(names, ", ")})
  if type(FitnessExercises.exercisesType) == "table" then
    local t = {}
    for k, v in pairs(FitnessExercises.exercisesType) do t[#t + 1] = tostring(k) end
    table.sort(t)
    ctx.emit({label = "exercisesType", v = table.concat(t, ", ")})
  end
end
local p = newp()
local f = p:getFitness()
try("fitness object", function() return tostring(f) end)
try("init", function() f:init() return "ok" end)
try("regularity map", function() return tostring(f:getRegularityMap()) end)
local list = { "squats", "pushups", "situps", "burpees", "barbellcurl", "dumbbellpress", "bicepscurl", "legpress" }
local xp = p:getXp()
for _, name in ipairs(list) do
  local q = newp(); local ff = q:getFitness(); pcall(function() ff:init() end)
  try("setCurrentExercise " .. name, function() ff:setCurrentExercise(name) return tostring(ff:getCurrentExe()) end)
  try("repeat 1 " .. name, function()
    local fb, sb = q:getXp():getXP(Perks.Fitness), q:getXp():getXP(Perks.Strength)
    local eb = q:getStats():get(CharacterStat.ENDURANCE)
    ff:exerciseRepeat()
    return string.format("fitness+%.4f strength+%.4f endurance %.4f->%.4f regularity=%s", q:getXp():getXP(Perks.Fitness) - fb, q:getXp():getXP(Perks.Strength) - sb, eb, q:getStats():get(CharacterStat.ENDURANCE), tostring(ff:getRegularity(name)))
  end)
  try("repeat 10 more " .. name, function()
    local fb, sb = q:getXp():getXP(Perks.Fitness), q:getXp():getXP(Perks.Strength)
    for _ = 1, 10 do ff:exerciseRepeat() end
    return string.format("fitness+%.4f strength+%.4f regularity=%s", q:getXp():getXP(Perks.Fitness) - fb, q:getXp():getXP(Perks.Strength) - sb, tostring(ff:getRegularity(name)))
  end)
end
ctx.emit({kind = "end"})
