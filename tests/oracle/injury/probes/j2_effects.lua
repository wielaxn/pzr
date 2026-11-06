-- j2: what a wound infection does and what clears it; how fast a bandage turns dirty. Raw multiplier 4.5 unless a row says otherwise.
local T0 = ctx.ms()
local function over() return ctx.ms() - T0 > 800000 end
local function give(p, full) local it = instanceItem(full); p:getInventory():AddItem(it); return it end
local W = {
  scratch = function(bp) bp:setScratched(true, false) end,
  cut = function(bp) bp:setCut(true) end,
  deep = function(bp) bp:generateDeepWound() end,
  deepshard = function(bp) bp:generateDeepShardWound() end,
  bite = function(bp) bp:SetBitten(true) end,
  bullet = function(bp) bp:damageFromFirearm(10) end,
  glass = function(bp) bp:SetScratchedWindow(true) end,
  burn = function(bp) bp:setBurned() end,
  none = function(bp) end,
}
local function body(kind, part, mut)
  local p = newp()
  local bd = p:getBodyDamage()
  local bp = bd:getBodyPart(BodyPartType[part or "Torso_Upper"])
  W[kind](bp)
  if mut then mut(bp, p, bd) end
  return p, bd, bp
end
local function st(p, bd, bp)
  return {lvl = bp:getWoundInfectionLevel(), flag = bp:isInfectedWound(), h = bp:getHealth(), overall = bd:getOverallBodyHealth(), gen = bd:getGeneralWoundInfectionLevel(), sick = stat(p, "SICKNESS"), sickm = moodle(p, "SICK"), temp = stat(p, "TEMPERATURE"), fever = stat(p, "ZOMBIE_FEVER"), pain = stat(p, "PAIN"), life = bp:getBandageLife(), dirty = bp:isBandageDirty(), bandaged = bp:bandaged(), alc = bp:getAlcoholLevel(), cut = bp:getCutTime(), scr = bp:getScratchTime(), dead = p:isDead()}
end
local function run(label, p, bd, bp, U, every, extra)
  for k = 0, U do
    if k % every == 0 then
      local s = st(p, bd, bp)
      s.kind = "course"; s.label = label; s.upd = k
      if extra then for a, b in pairs(extra) do s[a] = b end end
      ctx.emit(s)
    end
    if k < U then
      if k % 20 == 0 then breathe() end
      p:update()
    end
  end
end
setm(4.5)
-- C. what a preset infection level does (scratch with the flag on Hand_L, no bandage; then the torso): 2000 updates
for _, L in ipairs({0, 0.5, 2, 5, 10, 25, 50, 100}) do
  if not over() then
    local p, bd, bp = body("scratch", "Hand_L", function(bp) bp:setInfectedWound(true); bp:setWoundInfectionLevel(L); bp:setScratchTime(15) end)
    run("scratch Hand_L flag level " .. L, p, bd, bp, 2000, 500)
  end
end
-- C2. same level on a bandaged (clean, life 4) cut and on a part with no wound at all
for _, L in ipairs({5, 50}) do
  local p, bd, bp = body("cut", "Torso_Upper", function(bp) bp:setInfectedWound(true); bp:setWoundInfectionLevel(L); bp:setBandaged(true, 4, false, "Bandage") end)
  run("cut clean bandage level " .. L, p, bd, bp, 2000, 500)
  local p, bd, bp = body("cut", "Torso_Upper", function(bp) bp:setInfectedWound(true); bp:setWoundInfectionLevel(L); bp:setBandaged(true, 0, false, "Bandage") end)
  run("cut dirty bandage level " .. L, p, bd, bp, 2000, 500)
  local p, bd, bp = body("none", "Torso_Upper", function(bp) bp:setInfectedWound(true); bp:setWoundInfectionLevel(L) end)
  run("no wound, flag level " .. L, p, bd, bp, 2000, 500)
  local p, bd, bp = body("none", "Torso_Upper", function(bp) bp:setWoundInfectionLevel(L) end)
  run("no wound, level only " .. L, p, bd, bp, 2000, 500)
end
-- D. what clears it: a cut on the torso, flag on, level 3, 1200 updates; the treatment is given at update 0
local TREAT = {
  {"none", function(p, bd, bp) end},
  {"flag off only", function(p, bd, bp) bp:setInfectedWound(false) end},
  {"level 0 only", function(p, bd, bp) bp:setWoundInfectionLevel(0) end},
  {"flag off and level 0", function(p, bd, bp) bp:setInfectedWound(false); bp:setWoundInfectionLevel(0) end},
  {"alcohol level 4", function(p, bd, bp) bp:setAlcoholLevel(4) end},
  {"disinfect action", function(p, bd, bp) local a = ISDisinfect:new(p, p, give(p, "Base.AlcoholWipes"), bp); a:complete() end},
  {"clean bandage life 4", function(p, bd, bp) bp:setBandaged(true, 4, false, "Bandage") end},
  {"clean bandage life 0.5", function(p, bd, bp) bp:setBandaged(true, 0.5, false, "Bandage") end},
  {"alcohol bandage life 4", function(p, bd, bp) bp:setBandaged(true, 4, true, "Bandage") end},
  {"dirty bandage life 0", function(p, bd, bp) bp:setBandaged(true, 0, false, "Bandage") end},
  {"stitches", function(p, bd, bp) local a = ISStitch:new(p, p, give(p, "Base.SutureNeedle"), bp, true); a:complete() end},
  {"plantain factor 1", function(p, bd, bp) bp:setPlantainFactor(1) end},
  {"comfrey factor 1", function(p, bd, bp) bp:setComfreyFactor(1) end},
  {"garlic factor 1", function(p, bd, bp) bp:setGarlicFactor(1) end},
  {"reduce infection power 50", function(p, bd, bp) p:setReduceInfectionPower(50) end},
  {"antibiotics item carried", function(p, bd, bp) give(p, "Base.Antibiotics") end},
}
for _, t in ipairs(TREAT) do
  if not over() then
    local p, bd, bp = body("cut", "Torso_Upper", function(bp) bp:setInfectedWound(true); bp:setWoundInfectionLevel(3) end)
    local ok, e = pcall(t[2], p, bd, bp)
    run("treat " .. t[1], p, bd, bp, 1200, 400, {ok = ok, err = (not ok) and tostring(e) or nil, rip = p:getReduceInfectionPower()})
  end
end
-- D2. the same treatments on a fresh cut (flag off, level 0): does the infection still come?
for _, t in ipairs({TREAT[1], TREAT[5], TREAT[6], TREAT[7], TREAT[9], TREAT[10], TREAT[11], TREAT[15]}) do
  if not over() then
    local p, bd, bp = body("cut", "Torso_Upper")
    local ok, e = pcall(t[2], p, bd, bp)
    run("fresh " .. t[1], p, bd, bp, 1500, 500, {ok = ok})
  end
end
-- E. bandage life: loss per update by kind, part, bleeding time and wound time; 40 updates at 9, life power 4
setm(9)
local function lifeloss(label, kind, part, mut)
  local p, bd, bp = body(kind, part, function(bp, p, bd) if mut then mut(bp) end; bp:setBandaged(true, 4, false, "Bandage") end)
  local l0 = bp:getBandageLife()
  for k = 1, 40 do p:update() end
  local l1 = bp:getBandageLife()
  ctx.emit({kind = "life", label = label, wound = kind, part = part, l0 = l0, l1 = l1, per_m = (l0 - l1) / 40 / 9, bleed = bp:getBleedingTime(), cut = bp:getCutTime(), scr = bp:getScratchTime(), deep = bp:getDeepWoundTime(), dirty = bp:isBandageDirty()})
end
for _, kind in ipairs({"scratch", "cut", "deep", "deepshard", "bite", "bullet", "glass", "burn"}) do
  lifeloss("default", kind, "Torso_Upper")
end
for _, part in ipairs({"Hand_L", "Head", "Neck", "Torso_Lower", "UpperLeg_L", "Foot_L"}) do
  lifeloss("part", "cut", part)
end
for _, b in ipairs({0, 0.5, 2, 8, 30}) do
  lifeloss("bleeding time " .. b, "cut", "Torso_Upper", function(bp) bp:setBleedingTime(b) end)
end
for _, c in ipairs({1, 5, 30, 60}) do
  lifeloss("cut time " .. c, "cut", "Torso_Upper", function(bp) bp:setCutTime(c) end)
end
for _, d in ipairs({3, 8, 30}) do
  lifeloss("deep time " .. d, "deep", "Torso_Upper", function(bp) bp:setDeepWoundTime(d) end)
end
for _, c in ipairs({1, 5, 30}) do
  lifeloss("scratch time " .. c, "scratch", "Torso_Upper", function(bp) bp:setScratchTime(c) end)
end
lifeloss("cut and scratch", "cut", "Torso_Upper", function(bp) bp:setScratched(true, false) end)
lifeloss("cut and deep", "cut", "Torso_Upper", function(bp) bp:generateDeepWound() end)
lifeloss("cut with flag", "cut", "Torso_Upper", function(bp) bp:setInfectedWound(true) end)
lifeloss("cut level 5", "cut", "Torso_Upper", function(bp) bp:setInfectedWound(true); bp:setWoundInfectionLevel(5) end)
lifeloss("cut alcohol 4", "cut", "Torso_Upper", function(bp) bp:setAlcoholLevel(4) end)
lifeloss("cut stitched", "cut", "Torso_Upper", function(bp) bp:setStitched(true) end)
-- bandage with power 4 on a wound that is not there
local p, bd, bp = body("none", "Torso_Upper", function(bp) bp:setBandaged(true, 4, false, "Bandage") end)
local l0 = bp:getBandageLife(); for k = 1, 40 do p:update() end
ctx.emit({kind = "life", label = "no wound", l0 = l0, l1 = bp:getBandageLife()})
-- E2. a bandage of life 4 on a cut in the real world's time: the bot's own character is not touched; time to dirty by kind at 4.5
setm(4.5)
for _, kind in ipairs({"scratch", "cut", "bite", "deep"}) do
  if not over() then
    local p, bd, bp = body(kind, "Torso_Upper", function(bp) bp:setBandaged(true, 4, false, "Bandage") end)
    local first = -1
    for k = 1, 40000 do
      if k % 25 == 0 then breathe() end
      p:update()
      if bp:isBandageDirty() then first = k break end
    end
    ctx.emit({kind = "dirtytime", wound = kind, upd = first, life = bp:getBandageLife(), flag = bp:isInfectedWound(), lvl = bp:getWoundInfectionLevel(), ms = ctx.ms() - T0})
  end
end
