-- j7: the details of what a wound infection does and what reduces it (script-made character, raw multiplier 4.5 unless a row says otherwise)
local T0 = ctx.ms()
local function give(p, full) local it = instanceItem(full); p:getInventory():AddItem(it); return it end
local function mk(kind, part)
  local p = newp()
  local bd = p:getBodyDamage()
  local bp = bd:getBodyPart(BodyPartType[part or "Torso_Upper"])
  if kind == "scratch" then bp:setScratched(true, false) elseif kind == "cut" then bp:setCut(true) elseif kind == "deep" then bp:generateDeepWound() elseif kind == "none" then end
  return p, bd, bp
end
setm(4.5)
emit_default = optget("WoundInfectionFactor")
ctx.emit({kind = "j7opts", factor = emit_default, severity = optget("InjurySeverity"), mort = optget("ZombieLore.Mortality")})
local function steps(p, bp, U)
  local d, h = {}, bp:getHealth()
  for k = 1, U do if k % 100 == 0 then breathe() end p:update(); local h2 = bp:getHealth(); d[k] = h2 - h; h = h2 end
  return d
end
local function mean(t, a, b) local s = 0 for i = a, b do s = s + t[i] end return s / (b - a + 1) end
-- A. flagged and unflagged wounds, the part's own numbers
for _, kind in ipairs({"scratch", "cut", "deep"}) do
  for _, L in ipairs({-1, 0, 0.001, 1, 5, 10}) do
    local p, bd, bp = mk(kind)
    if L >= 0 then bp:setInfectedWound(true); bp:setWoundInfectionLevel(L) end
    local before = snap(bp)
    local d = steps(p, bp, 105)
    local s = snap(bp)
    ctx.emit({kind = "infA", wound = kind, level = L, d1 = d[1], d2 = d[2], d3 = d[3], late = mean(d, 6, 105), pain1 = before.Pain, pain = s.Pain, bleedtime0 = before.BleedingTime, bleedtime = s.BleedingTime, bleeding = s.bleeding, lvl = s.WoundInfectionLevel, flag = s.InfectedWound, addpain = s.AdditionalPain, painstat = stat(p, "PAIN")})
  end
end
-- B. levels above the cap; first update and later; and the sandbox factor at the cap
for _, L in ipairs({9, 10, 10.01, 10.5, 11, 15, 30}) do
  local p, bd, bp = mk("scratch", "Hand_L")
  bp:setInfectedWound(true); bp:setWoundInfectionLevel(L)
  local d = steps(p, bp, 30)
  ctx.emit({kind = "infB", level = L, d1 = d[1], d2 = d[2], late = mean(d, 3, 30), lvl = bp:getWoundInfectionLevel()})
end
for _, f in ipairs({0, 1, 5, 10}) do
  opt("WoundInfectionFactor", f)
  local p, bd, bp = mk("scratch", "Hand_L")
  bp:setInfectedWound(true); bp:setWoundInfectionLevel(10); bp:setScratchTime(25)
  local h0, o0 = bp:getHealth(), bd:getHealth()
  local d = steps(p, bp, 600)
  ctx.emit({kind = "infB2", factor = f, d1 = d[1], late = mean(d, 2, 600), lvl = bp:getWoundInfectionLevel(), overall = bd:getOverallBodyHealth(), sick = stat(p, "SICKNESS"), pain = stat(p, "PAIN"), temp = stat(p, "TEMPERATURE"), partpain = bp:getPain()})
end
opt("WoundInfectionFactor", emit_default)
-- C. what reduces the level: alcohol on the part, the character's reduce-infection power, garlic; rates per update and how the source itself falls
local function reduce(label, prep, U)
  local p, bd, bp = mk("scratch", "Hand_L")
  bp:setInfectedWound(true); bp:setWoundInfectionLevel(5); bp:setScratchTime(25)
  prep(p, bd, bp)
  local rows = {}
  for k = 0, U do
    if k % math.floor(U / 6) == 0 then rows[#rows + 1] = string.format("%d:%.5f/%.4f/%.4f/%s/%s", k, bp:getWoundInfectionLevel(), bp:getAlcoholLevel(), bp:getGarlicFactor(), tostring(p:getReduceInfectionPower()), tostring(bp:isInfectedWound())) end
    if k < U then p:update() end
    if k % 100 == 0 then breathe() end
  end
  ctx.emit({kind = "infC", label = label, rows = table.concat(rows, " ")})
end
for _, a in ipairs({0.5, 1, 2, 4, 8}) do reduce("alcohol " .. a, function(p, bd, bp) bp:setAlcoholLevel(a) end, 3000) end
for _, r in ipairs({1, 10, 50, 100}) do reduce("reduce power " .. r, function(p, bd, bp) p:setReduceInfectionPower(r) end, 3000) end
for _, g in ipairs({0.5, 1, 2, 5}) do reduce("garlic " .. g, function(p, bd, bp) bp:setGarlicFactor(g) end, 3000) end
reduce("alcohol 4 + power 50", function(p, bd, bp) bp:setAlcoholLevel(4); p:setReduceInfectionPower(50) end, 3000)
reduce("alcohol bandage 4 (clean)", function(p, bd, bp) bp:setBandaged(true, 4, true, "Bandage") end, 3000)
reduce("alcohol bandage 1000", function(p, bd, bp) bp:setBandaged(true, 1000, true, "Bandage") end, 3000)
reduce("plain bandage 1000", function(p, bd, bp) bp:setBandaged(true, 1000, false, "Bandage") end, 3000)
reduce("alcohol bandage 0 (dirty)", function(p, bd, bp) bp:setBandaged(true, 0, true, "Bandage") end, 3000)
reduce("stitched", function(p, bd, bp) bp:setStitched(true) end, 3000)
-- the same alcohol at the other multipliers
for _, m in ipairs({1, 9}) do setm(m); reduce("alcohol 4 at m " .. m, function(p, bd, bp) bp:setAlcoholLevel(4) end, 3000) end
setm(4.5)
-- D. the pill and the herbs by the shipped actions (Lua errors are caught)
local function tryact(label, fn)
  local p, bd, bp = mk("scratch", "Hand_L")
  bp:setInfectedWound(true); bp:setWoundInfectionLevel(5); bp:setScratchTime(25)
  local r0 = p:getReduceInfectionPower()
  local ok, e = pcall(fn, p, bd, bp)
  local r1 = p:getReduceInfectionPower()
  for k = 1, 600 do p:update() end
  ctx.emit({kind = "infD", label = label, ok = ok, err = (not ok) and tostring(e) or nil, rip0 = r0, rip1 = r1, rip_after = p:getReduceInfectionPower(), lvl = bp:getWoundInfectionLevel()})
end
tryact("antibiotics, pill action (p, item, 100)", function(p) local it = give(p, "Base.Antibiotics"); ISTakePillAction:new(p, it, 100):complete() end)
tryact("antibiotics, pill action (p, item)", function(p) local it = give(p, "Base.Antibiotics"); ISTakePillAction:new(p, it):complete() end)
tryact("marigold eaten", function(p) local it = give(p, "Base.Marigold"); ISEatFoodAction:new(p, it, 1):complete() end)
tryact("marigold dried eaten", function(p) local it = give(p, "Base.MarigoldDried"); ISEatFoodAction:new(p, it, 1):complete() end)
tryact("garlic eaten", function(p) local it = give(p, "Base.Garlic"); ISEatFoodAction:new(p, it, 1):complete() end)
tryact("antibiotics eaten (food action)", function(p) local it = give(p, "Base.Antibiotics"); ISEatFoodAction:new(p, it, 1):complete() end)
-- E. healing to the end: a clean bandaged cut at m = 100; the infection and the flag when the wound time reaches 0
setm(100)
local function heal(label, kind, mut, U, every)
  local p, bd, bp = mk(kind, "Torso_Upper")
  mut(p, bd, bp)
  local rows = {}
  for k = 0, U do
    if k % every == 0 then rows[#rows + 1] = string.format("%d:%.4f/%.3f/%.3f/%s/%.3f", k, bp:getWoundInfectionLevel(), bp:getCutTime() + bp:getScratchTime() + bp:getDeepWoundTime(), bp:getHealth(), tostring(bp:isInfectedWound()), bp:getBandageLife()) end
    if k < U then p:update() end
  end
  ctx.emit({kind = "infE", label = label, rows = table.concat(rows, " "), cut = bp:isCut(), scratched = bp:scratched(), bandaged = bp:bandaged()})
end
heal("cut bandaged 1000, flag level 3", "cut", function(p, bd, bp) bp:setBandaged(true, 1000, false, "Bandage"); bp:setInfectedWound(true); bp:setWoundInfectionLevel(3); bp:setCutTime(15) end, 5000, 500)
heal("cut bandaged 1000, no flag", "cut", function(p, bd, bp) bp:setBandaged(true, 1000, false, "Bandage"); bp:setCutTime(15) end, 5000, 500)
heal("scratch bandaged 1000, flag level 3", "scratch", function(p, bd, bp) bp:setBandaged(true, 1000, false, "Bandage"); bp:setInfectedWound(true); bp:setWoundInfectionLevel(3); bp:setScratchTime(10) end, 4000, 500)
heal("scratch unbandaged, flag level 3", "scratch", function(p, bd, bp) bp:setInfectedWound(true); bp:setWoundInfectionLevel(3); bp:setScratchTime(10) end, 12000, 1000)
setm(4.5)
-- F. what makes a bandage's life fall: the bleeding flag against the bleeding time, the infection flag, 40 updates at m = 9
setm(9)
local function lifeF(label, kind, mut)
  local p, bd, bp = mk(kind, "Torso_Upper")
  mut(bp)
  bp:setBandaged(true, 4, false, "Bandage")
  local l0 = bp:getBandageLife()
  for k = 1, 40 do p:update() end
  ctx.emit({kind = "lifeF", label = label, wound = kind, per_m = (l0 - bp:getBandageLife()) / 40 / 9, bleeding = bp:bleeding(), bt = bp:getBleedingTime()})
end
lifeF("cut, flag off, time 5", "cut", function(bp) bp:setBleeding(false); bp:setBleedingTime(5) end)
lifeF("cut, flag on, time 0", "cut", function(bp) bp:setBleeding(true); bp:setBleedingTime(0) end)
lifeF("cut, flag off, time 0", "cut", function(bp) bp:setBleeding(false); bp:setBleedingTime(0) end)
lifeF("cut, flag on, time 5", "cut", function(bp) bp:setBleeding(true); bp:setBleedingTime(5) end)
lifeF("scratch with bleeding time 5", "scratch", function(bp) bp:setBleeding(true); bp:setBleedingTime(5) end)
lifeF("deep, time 0", "deep", function(bp) bp:setBleedingTime(0); bp:setBleeding(false) end)
lifeF("bite, time 0", "bite", function(bp) bp:setBleedingTime(0); bp:setBleeding(false) end)
lifeF("fracture", "none", function(bp) bp:generateFracture(30) end)
lifeF("scratch + burn", "scratch", function(bp) bp:setBurned() end)
lifeF("scratch flagged level 1", "scratch", function(bp) bp:setInfectedWound(true); bp:setWoundInfectionLevel(1) end)
lifeF("bite flagged", "bite", function(bp) end)
lifeF("cut stitched flagged", "cut", function(bp) bp:setStitched(true); bp:setInfectedWound(true); bp:setWoundInfectionLevel(1) end)
setm(4.5)
