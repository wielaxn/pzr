-- j1: how a wound becomes infected (onset update of the infected-wound flag, by wound kind, bandage state, sandbox factor), at raw multiplier 4.5.
-- Every sample is a fresh scenario player with one wound on Torso_Upper; the part is read after each update.
local T0 = ctx.ms()
local W = {
  scratch = function(bp) bp:setScratched(true, false) end,
  cut = function(bp) bp:setCut(true) end,
  deep = function(bp) bp:generateDeepWound() end,
  deepshard = function(bp) bp:generateDeepShardWound() end,
  bite = function(bp) bp:SetBitten(true) end,
  bullet = function(bp) bp:damageFromFirearm(10) end,
  glass = function(bp) bp:SetScratchedWindow(true) end,
  burn = function(bp) bp:setBurned() end,
}
local function inf(bp) return bp:isInfectedWound() end
setm(4.5)
-- one sample: returns onset update (or -1), the start numbers and the level at the end
local POOL, POOLN = nil, 0
local function getp()
  if POOL == nil or POOLN >= 20 then POOL = newp(); POOLN = 0 end
  POOLN = POOLN + 1
  local bd = POOL:getBodyDamage()
  bd:RestoreToFullHealth()
  for _, n in ipairs(PARTS) do
    local bp = bd:getBodyPart(BodyPartType[n])
    bp:setBandaged(false, 0, false, "Bandage"); bp:setInfectedWound(false); bp:setWoundInfectionLevel(0); bp:setAlcoholLevel(0); bp:setStitched(false)
  end
  return POOL, bd
end
local function sample(kind, U, life, part, mut)
  if ctx.ms() - T0 > 800000 then return {first = -2, lvl = 0, life1 = 0, dirty1 = false, bleed = 0} end
  breathe()
  local p, bd = getp()
  local bp = bd:getBodyPart(BodyPartType[part or "Torso_Upper"])
  W[kind](bp)
  if mut then mut(bp, p) end
  if life then bp:setBandaged(true, life, false, "Bandage") end
  local s0 = snap(bp)
  local first = -1
  for k = 1, U do
    if k % 25 == 0 then breathe() end
    p:update()
    if first < 0 and inf(bp) then first = k end
  end
  local s1 = snap(bp)
  return {first = first, cut = s0.CutTime, bleed = s0.BleedingTime, deep = s0.DeepWoundTime, scr = s0.ScratchTime, bite = s0.BiteTime, h = s1.Health, lvl = s1.WoundInfectionLevel, life1 = s1.BandageLife, dirty1 = s1.BandageDirty, flag0 = s0.InfectedWound, lvl0 = s0.WoundInfectionLevel, band0 = s0.bandaged}
end
local function many(tag, kind, N, U, life, part, mut, extra)
  local f, l, c, b = {}, {}, {}, {}
  local dirty0 = 0
  for i = 1, N do
    local r = sample(kind, U, life, part, mut)
    if (r.flag0 and kind ~= "bite") or (r.lvl0 or 0) > 0 or (r.band0 and not life and not mut) then dirty0 = dirty0 + 1 end
    f[#f + 1] = r.first
    l[#l + 1] = string.format("%.5f", r.lvl)
    c[#c + 1] = string.format("%.1f", r.cut or r.deep or r.scr or r.bite or 0)
    b[#b + 1] = string.format("%.1f", r.bleed or 0)
  end
  local row = {kind = tag, dirty0 = dirty0, mx = gt:getMultiplier(), wound = kind, N = N, U = U, life = life, part = part, ms = ctx.ms() - T0, first = table.concat(f, " "), lvl = table.concat(l, " "), time = table.concat(c, " "), bleed = table.concat(b, " ")}
  if extra then for k, v in pairs(extra) do row[k] = v end end
  ctx.emit(row)
end
-- D. the part: a cut on each of the 17 parts, 60 samples
for _, part in ipairs(PARTS) do many("onsetD", "cut", 60, 3000, nil, part) end
-- F. the size of the wound: cut time and bleeding time set after the wound is made
for _, c in ipairs({1, 5, 30}) do many("onsetF", "cut", 100, 3000, nil, nil, function(bp) bp:setCutTime(c) end, {cuttime = c}) end
for _, b in ipairs({0, 4, 15}) do many("onsetF", "cut", 100, 3000, nil, nil, function(bp) bp:setBleedingTime(b) end, {bleedtime = b}) end
-- G. conditions of the part: alcohol, wetness, lowered health, a second wound on the part
many("onsetG", "cut", 100, 3000, nil, nil, function(bp) bp:setAlcoholLevel(4) end, {what = "alcohol 4"})
many("onsetG", "cut", 100, 3000, nil, nil, function(bp) bp:setWetness(100) end, {what = "wetness 100"})
many("onsetG", "cut", 100, 3000, nil, nil, function(bp) bp:SetHealth(50) end, {what = "health 50"})
many("onsetG", "cut", 100, 3000, nil, nil, function(bp) bp:setScratched(true, false) end, {what = "cut and scratch"})
many("onsetG", "cut", 100, 3000, nil, nil, function(bp) bp:generateDeepWound() end, {what = "cut and deep"})
many("onsetG", "cut", 100, 3000, nil, nil, function(bp) bp:setStitched(true) end, {what = "stitched"})
many("onsetG", "cut", 100, 3000, nil, nil, function(bp) bp:setInfectedWound(true) end, {what = "flag set at start"})
many("onsetG", "scratch", 100, 3000, nil, nil, function(bp) bp:setStitched(true) end, {what = "scratch stitched"})
-- E. read-only values of the part
do
  local p = newp(); local bd = p:getBodyDamage(); local bp = bd:getBodyPart(BodyPartType.Torso_Upper)
  bp:setCut(true)
  local row = {kind = "flagsE"}
  for _, f in ipairs({"hasBloodyClothing", "hasDirtyClothing", "isNeedBurnWash", "getLastTimeBurnWash", "getDeepWoundSpeedModifier", "getCutSpeedModifier", "getScratchSpeedModifier", "getBurnSpeedModifier", "getBandageNeededDamageLevel", "getPlantainFactor", "getComfreyFactor", "getGarlicFactor", "getDamageScaler", "getSkinSurface", "getInnerTemperature"}) do
    local ok, v = pcall(function() return bp[f](bp) end)
    row[f] = ok and v or "err"
  end
  ctx.emit(row)
end
for _, f in ipairs({0, 0.5, 5, 10}) do opt("WoundInfectionFactor", f); many("onsetC", "cut", 300, 3000, nil, nil, nil, {factor = f}) end
opt("WoundInfectionFactor", 1)
for _, m in ipairs({1, 9, 20}) do setm(m); many("onsetM", "cut", 300, 3000, nil, nil, nil, {m = m}) end
setm(4.5)
for _, kind in ipairs({"scratch", "deep"}) do many("onsetA", kind, 300, 3000) end
opt("WoundInfectionFactor", 1)
