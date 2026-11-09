-- pf3: the climbing failure score (the character's own query) by perks, traits, moodles and worn gloves.
local function sc(p) return {f = p:getClimbingFailChanceFloat(), i = p:getClimbingFailChanceInt()} end
local function row(label, p) local s = sc(p); ctx.emit({kind = "climb", label = label, score = s.f, int = s.i}) end
local function mk(traits, perks) local p = newp(traits); for k, v in pairs(perks or {}) do p:setPerkLevelDebug(Perks[k], v) end return p end
row("base", mk())
for _, pk in ipairs({"Fitness", "Strength", "Nimble"}) do for _, lv in ipairs({1, 5, 10}) do row(pk .. lv, mk(nil, {[pk] = lv})) end end
row("all5", mk(nil, {Fitness = 5, Strength = 5, Nimble = 5}))
row("all10", mk(nil, {Fitness = 10, Strength = 10, Nimble = 10}))
for _, tr in ipairs({"OBESE", "OVERWEIGHT", "CLUMSY", "ALL_THUMBS", "DEXTROUS", "BURGLAR", "GYMNAST"}) do
  row(tr, mk({tr})); row(tr .. "_all5", mk({tr}, {Fitness = 5, Strength = 5, Nimble = 5}))
end
row("obese+clumsy_all5", mk({"OBESE", "CLUMSY"}, {Fitness = 5, Strength = 5, Nimble = 5}))
row("clumsy+gymnast_all5", mk({"CLUMSY", "GYMNAST"}, {Fitness = 5, Strength = 5, Nimble = 5}))
-- moodles through the statistics: endurance, heavy load, drunk, pain
for _, e in ipairs({0.8, 0.7, 0.45, 0.2, 0.05}) do
  local p = mk(nil, {Fitness = 10, Strength = 10, Nimble = 10}); p:getStats():set(CharacterStat.ENDURANCE, e); for i = 1, 3 do p:update() end
  ctx.emit({kind = "climb", label = "endurance" .. e, level = p:getMoodles():getMoodleLevel(MoodleType.ENDURANCE), score = p:getClimbingFailChanceFloat(), int = p:getClimbingFailChanceInt()})
end
for _, w in ipairs({0, 7, 8, 9, 12, 14, 16, 20}) do
  local p = mk(nil, {Fitness = 10, Strength = 10, Nimble = 10})
  local n = 0; while p:getInventory():getCapacityWeight() < w and n < 200 do p:getInventory():AddItem("Base.Hammer"); n = n + 1 end
  for i = 1, 3 do p:update() end
  ctx.emit({kind = "climb", label = "load" .. w, weight = p:getInventory():getCapacityWeight(), maxw = p:getInventory():getMaxWeight(), level = p:getMoodles():getMoodleLevel(MoodleType.HEAVY_LOAD), score = p:getClimbingFailChanceFloat(), int = p:getClimbingFailChanceInt()})
end
for _, d in ipairs({20, 40, 60, 80}) do
  local p = mk(nil, {Fitness = 10, Strength = 10, Nimble = 10}); p:getStats():set(CharacterStat.INTOXICATION, d); for i = 1, 3 do p:update() end
  ctx.emit({kind = "climb", label = "drunk" .. d, level = p:getMoodles():getMoodleLevel(MoodleType.DRUNK), score = p:getClimbingFailChanceFloat(), int = p:getClimbingFailChanceInt()})
end
for _, pa in ipairs({20, 40, 60, 80}) do
  local p = mk(nil, {Fitness = 10, Strength = 10, Nimble = 10}); p:getStats():set(CharacterStat.PAIN, pa); for i = 1, 3 do p:update() end
  ctx.emit({kind = "climb", label = "pain" .. pa, level = p:getMoodles():getMoodleLevel(MoodleType.PAIN), score = p:getClimbingFailChanceFloat(), int = p:getClimbingFailChanceInt()})
end
-- gloves
local p = mk(nil, {Fitness = 5, Strength = 5, Nimble = 5})
local ok, it = pcall(function() return p:getInventory():AddItem("Base.Gloves_LeatherGloves") end)
if ok and it then pcall(function() p:setWornItem(it:getBodyLocation(), it) end) end
ctx.emit({kind = "climb", label = "leather_gloves_all5", worn = tostring(p:isWearingGloves()), awkward = tostring(p:isWearingAwkwardGloves()), score = p:getClimbingFailChanceFloat()})
local p2 = mk(nil, {Fitness = 5, Strength = 5, Nimble = 5})
local ok2, it2 = pcall(function() return p2:getInventory():AddItem("Base.Gloves_Surgical") end)
if ok2 and it2 then pcall(function() p2:setWornItem(it2:getBodyLocation(), it2) end) end
ctx.emit({kind = "climb", label = "surgical_gloves_all5", worn = tostring(p2:isWearingGloves()), awkward = tostring(p2:isWearingAwkwardGloves()), score = p2:getClimbingFailChanceFloat()})

-- rope climbing speed (the character's own query) by effective strength: skill levels, moodles, traits, gloves, up and down
local function spd(label, p) ctx.emit({kind = "ropespeed", label = label, up = p:getClimbRopeSpeed(false), down = p:getClimbRopeSpeed(true)}) end
for lv = 0, 10 do spd("strength" .. lv, mk(nil, {Strength = lv})) end
for lv = 0, 10 do spd("fitness" .. lv, mk(nil, {Fitness = lv})) end
spd("str5_fit8", mk(nil, {Strength = 5, Fitness = 8}))
for _, tr in ipairs({"OBESE", "OVERWEIGHT", "ALL_THUMBS", "DEXTROUS", "BURGLAR", "GYMNAST"}) do spd("str6_" .. tr, mk({tr}, {Strength = 6})) end
for _, w in ipairs({0, 8, 12, 16, 20}) do
  local p = mk(nil, {Strength = 8})
  local n = 0; while p:getInventory():getCapacityWeight() < w and n < 200 do p:getInventory():AddItem("Base.Hammer"); n = n + 1 end
  for i = 1, 3 do p:update() end
  local r = {kind = "ropespeed", label = "str8_load" .. w, load_level = p:getMoodles():getMoodleLevel(MoodleType.HEAVY_LOAD), up = p:getClimbRopeSpeed(false), down = p:getClimbRopeSpeed(true)}
  ctx.emit(r)
end

-- zombies on the climber's square: the penalty term and what it does to the score
do
  local bx, by = math.floor(bot:getX()) + 3, math.floor(bot:getY()) + 6
  local sq = getCell():getGridSquare(bx, by, 0)
  if sq then
    for nz = 0, 3 do
      local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bx + 0.5, by + 0.5, 0)
      for k, v in pairs({Fitness = 5, Strength = 5, Nimble = 5}) do p:setPerkLevelDebug(Perks[k], v) end
      local made = {}
      for i = 1, nz do
        local ok, list = pcall(function() return addZombiesInOutfit(bx, by, 0, 1, nil, 50, false, false, false, false, false, false, 1.0) end)
        if ok and list and list:size() > 0 then made[#made + 1] = list:get(0) end
      end
      ctx.tick(1)
      ctx.emit({kind = "climb", label = "zombies_on_square_" .. nz, made = #made, square = tostring(p:getCurrentSquare() ~= nil), penalty = p:nearbyZombieClimbPenalty(), score = p:getClimbingFailChanceFloat(), int = p:getClimbingFailChanceInt()})
      for _, z in ipairs(made) do pcall(function() z:removeFromWorld(); z:removeFromSquare() end) end
    end
  end
end
ctx.emit({kind = "end"})
