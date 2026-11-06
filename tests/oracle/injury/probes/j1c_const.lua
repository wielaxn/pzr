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
-- constant-state onset: the bandage life is kept at 1000 (stays clean), 0 (stays dirty) or none, for the whole run
for _, kind in ipairs({"scratch", "cut", "deep", "glass"}) do
  many("onsetS", kind, 500, 3000, nil, nil, nil, {state = "none"})
  many("onsetS", kind, 500, 3000, 1000, nil, nil, {state = "clean 1000"})
  many("onsetS", kind, 500, 3000, 0, nil, nil, {state = "dirty 0"})
end
-- alcohol bandage (clean) and a stitched wound
many("onsetS", "cut", 300, 3000, nil, nil, function(bp) bp:setBandaged(true, 1000, true, "Bandage") end, {state = "alcohol bandage 1000"})
many("onsetS", "cut", 300, 3000, nil, nil, function(bp) bp:setStitched(true) end, {state = "stitched"})
many("onsetS", "scratch", 300, 3000, nil, nil, function(bp) bp:setStitched(true) end, {state = "stitched"})
-- the bandage put on after the wound has been infected (at update 600): a separate loop
local function late(kind, life, N)
  local rows = {}
  for i = 1, N do
    breathe()
    local p = newp(); local bd = p:getBodyDamage(); local bp = bd:getBodyPart(BodyPartType.Torso_Upper)
    W[kind](bp)
    bp:setInfectedWound(true); bp:setWoundInfectionLevel(1)
    for k = 1, 600 do p:update() end
    local a = bp:getWoundInfectionLevel()
    bp:setBandaged(true, life, false, "Bandage")
    for k = 1, 600 do p:update() end
    rows[#rows + 1] = string.format("%.5f/%.5f/%s", a, bp:getWoundInfectionLevel(), tostring(bp:isInfectedWound()))
  end
  ctx.emit({kind = "late", wound = kind, life = life, rows = table.concat(rows, " ")})
end
late("cut", 1000, 5); late("cut", 0, 5); late("scratch", 1000, 5); late("scratch", 0, 5)
