-- DANGER-PROBE-4 (server, joined after tests/oracle/injury/probes/lib.lua): the body's health terms on script-made players updated with p:update() at the raw multiplier m = 4.5.
-- One measured part (an untouched part set to 50, or to 100 where the term is a loss only) is read per update; every step is divided by m in the report.
--   BL  Bleeding: n = 0 to 6 bleeding cuts (bleeding time 4, no neck) against the same cuts with the bleeding stopped (the control): the step of the measured part; the Bleeding
--       moodle level; and the Neck alone (cut, bleeding time 4) with its control
--   HT  Hungry 4 (Hunger 0.95) and Thirst 4 (Thirst 0.95) on Hand_L (share 10), Torso_Upper (35) and Neck (70) at 50, and both
--   SK  Sick 4 (the sickness statistic 0.95) with and without a larger infection statistic
--   HL  Heavy Load 3 and 4: the step of an untouched part at 100 over 600 updates (1 in 10 per update: sums, counts of loss updates)
--   PO  Poison above 10 and Sick at least 1
--   FE  the Food Eaten timer after a cooked meal and a raw meal at Hunger 0
--   SL  asleep with and without Hungry 4
--   PR  the pain-tablet reserve: its fall per update
local function g(o, n, ...)
  local a = {...}
  local ok, v = pcall(function() return o[n](o, unpack(a)) end)
  if ok then return v end
  return "E:" .. tostring(v):sub(1, 60)
end
setm(4.5)
local function steps(p, bp, U)
  local out, h = {}, bp:getHealth()
  for k = 1, U do
    p:update()
    out[#out + 1] = bp:getHealth() - h
    h = bp:getHealth()
  end
  return out
end
local function mean(t, a, b) local s = 0 for i = a, b do s = s + t[i] end return s / (b - a + 1) end
local function f5(t, a, b) local s = {} for i = a, b do s[#s + 1] = string.format("%.5f", t[i]) end return table.concat(s, " ") end
local function stats_set(p, tbl) for k, v in pairs(tbl or {}) do p:getStats():set(CharacterStat[k], v) end end
-- the generic cell: a player, the measured part at `h0`, a preparation, `U` updates
local function cell(tag, part, h0, prep, U)
  setm(4.5)
  local p = newp()
  local bd = p:getBodyDamage()
  local bp = bd:getBodyPart(BodyPartType[part])
  bp:SetHealth(h0)
  if prep then prep(p, bd) end
  local g0 = bd:getHealth()
  local d = steps(p, bp, U)
  ctx.emit({kind = "cell", tag = tag, part = part, h0 = h0, U = U, first5 = f5(d, 1, math.min(5, U)), mean2 = mean(d, 2, U), mean = mean(d, 1, U), sum = (bp:getHealth() - h0), dG = (bd:getHealth() - g0) / U,
    bleeding_m = moodle(p, "BLEEDING"), hungry = moodle(p, "HUNGRY"), thirst = moodle(p, "THIRST"), sick = moodle(p, "SICK"), heavy = moodle(p, "HEAVY_LOAD"), nbleed = bd:getNumPartsBleeding(),
    pain = stat(p, "PAIN"), dead = p:isDead(), mult = gt:getMultiplier()})
end
-- BL
local WOUND_PARTS = {"Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head"}
local function cuts(n, bleed, withNeck)
  return function(p, bd)
    for i = 1, n do
      local bp = bd:getBodyPart(BodyPartType[WOUND_PARTS[i]])
      bp:setCut(true)
      bp:setBleedingTime(4)
      if not bleed then bp:setBleeding(false) bp:setBleedingTime(0) end
    end
    if withNeck then
      local bp = bd:getBodyPart(BodyPartType.Neck)
      bp:setCut(true) bp:setBleedingTime(4)
      if not bleed then bp:setBleeding(false) bp:setBleedingTime(0) end
    end
  end
end
for n = 0, 6 do
  cell("BL_n" .. n .. "_bleeding", "Foot_L", 50, cuts(n, true), 12)
  cell("BL_n" .. n .. "_control", "Foot_L", 50, cuts(n, false), 12)
end
cell("BL_neck_bleeding", "Foot_L", 50, cuts(0, true, true), 12)
cell("BL_neck_control", "Foot_L", 50, cuts(0, false, true), 12)
-- HT
for _, part in ipairs({"Hand_L", "Torso_Upper", "Neck"}) do
  cell("HT_none_" .. part, part, 50, nil, 12)
  cell("HT_hungry4_" .. part, part, 50, function(p) stats_set(p, {HUNGER = 0.95}) end, 12)
  cell("HT_thirst4_" .. part, part, 50, function(p) stats_set(p, {THIRST = 0.95}) end, 12)
  cell("HT_both4_" .. part, part, 50, function(p) stats_set(p, {HUNGER = 0.95, THIRST = 0.95}) end, 12)
end
-- SK
cell("SK_sick4", "Hand_L", 50, function(p) stats_set(p, {SICKNESS = 0.95}) end, 12)
cell("SK_sick4_inflarger", "Hand_L", 50, function(p) stats_set(p, {SICKNESS = 0.95, ZOMBIE_INFECTION = 99}) end, 12)
cell("SK_sick0_control", "Hand_L", 50, nil, 12)
do
  local names = {}
  local vals = g(CharacterStat, "values")
  if type(vals) ~= "string" then for i = 0, vals:size() - 1 do names[#names + 1] = tostring(vals:get(i)) end end
  ctx.emit({kind = "statnames", v = table.concat(names, " ")})
end
for _, v in ipairs({0.95, 95}) do
  cell("SK_foodsick" .. v, "Hand_L", 50, function(p) stats_set(p, {FOOD_SICKNESS = v}) end, 12)
  cell("SK_foodsick" .. v .. "_inflarger", "Hand_L", 50, function(p) stats_set(p, {FOOD_SICKNESS = v, ZOMBIE_INFECTION = 99.9}) end, 12)
end
cell("SK_foodsick_only_stat_set_then_nothing", "Hand_L", 50, function(p) stats_set(p, {FOOD_SICKNESS = 50, SICKNESS = 0.95}) end, 12)
-- HL: heavy load 3 and 4: for 6 players each, the update indices of the loss events of an untouched part at 100 (an event is a step below -1e-9), until overall health is at 75
for _, want in ipairs({3, 4}) do
  for rep = 1, 6 do
    setm(4.5)
    local p = newp()
    local bd = p:getBodyDamage()
    local inv = p:getInventory()
    local k = 0
    while moodle(p, "HEAVY_LOAD") < want and k < 400 do inv:AddItem("Base.Axe") k = k + 1 p:update() end
    local lvl = moodle(p, "HEAVY_LOAD")
    local bp = bd:getBodyPart(BodyPartType.Foot_L)
    local h, ev, amounts, u = bp:getHealth(), {}, {}, 0
    local g0 = bd:getHealth()
    while u < 1200 and bd:getHealth() > 75.5 do
      u = u + 1
      p:update()
      local h2 = bp:getHealth()
      if h2 - h < -1e-9 then ev[#ev + 1] = u amounts[#amounts + 1] = string.format("%.4f", h2 - h) end
      h = h2
    end
    ctx.emit({kind = "HL", want = want, rep = rep, level = lvl, axes = k, weight = inv:getCapacityWeight(), max = p:getMaxWeight(), updates = u, events = #ev, overall0 = g0, overall = bd:getHealth(),
      amount_first = amounts[1], amount_last = amounts[#amounts], at = table.concat(ev, ",")})
  end
end
-- PO
cell("PO_poison30_sick", "Hand_L", 50, function(p) stats_set(p, {POISON = 30, SICKNESS = 0.3}) end, 12)
cell("PO_poison30_nosick", "Hand_L", 50, function(p) stats_set(p, {POISON = 30}) end, 12)
-- FE: the food eaten timer (eating at Hunger 0, raw, cooked, a large hunger value, and eating when hungry)
local function eat(tag, name, mod, hunger0)
  setm(4.5)
  local p = newp()
  local bd = p:getBodyDamage()
  p:getStats():set(CharacterStat.HUNGER, hunger0 or 0)
  local food = instanceItem(name)
  if mod then mod(food) end
  local row = {kind = "FE", tag = tag, item = name, cooked = tostring(g(food, "isCooked")), hunger = tostring(g(food, "getHungChange")), hunger0 = hunger0 or 0, timer0 = tostring(g(bd, "getHealthFromFoodTimer"))}
  p:getInventory():AddItem(food)
  row.eat = tostring(g(p, "Eat", food, 1.0))
  row.timer1 = tostring(g(bd, "getHealthFromFoodTimer"))
  local bp = bd:getBodyPart(BodyPartType.Hand_L)
  bp:SetHealth(50)
  p:update()
  row.timer2 = tostring(g(bd, "getHealthFromFoodTimer"))
  local d = steps(p, bp, 4)
  row.steps = f5(d, 1, 4)
  ctx.emit(row)
end
eat("raw_hunger0", "Base.Burger")
eat("cooked_hunger0", "Base.Burger", function(f) f:setCooked(true) end)
eat("raw_big_hunger0", "Base.Burger", function(f) f:setHungChange(-0.9) end)
eat("cooked_big_hunger0", "Base.Burger", function(f) f:setHungChange(-0.9) f:setCooked(true) end)
eat("raw_hungry", "Base.Burger", nil, 0.5)
eat("steak_raw", "Base.Steak")
eat("steak_cooked", "Base.Steak", function(f) f:setCooked(true) end)
-- SL
cell("SL_asleep_none", "Hand_L", 50, function(p) p:setAsleep(true) end, 12)
cell("SL_asleep_hungry4", "Hand_L", 50, function(p) p:setAsleep(true) stats_set(p, {HUNGER = 0.95}) end, 12)
-- PR
do
  setm(4.5)
  local p = newp()
  local bd = p:getBodyDamage()
  local r0 = g(bd, "getPainReduction")
  local set = g(bd, "setPainReduction", 20)
  local rows = {}
  for k = 1, 8 do p:update() rows[#rows + 1] = string.format("%.5f", g(bd, "getPainReduction")) end
  ctx.emit({kind = "PR", r0 = r0, set = tostring(set), rows = table.concat(rows, " "), mult = gt:getMultiplier()})
end
ctx.emit({kind = "end"})
