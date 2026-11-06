-- i16: statistical: new-wound numbers (N draws) over all parts; the effect of the injury-severity option and of the healer traits; stitch times and wound infection by doctor level
local N = 1000
local function agg(p, bd, bp, maker, N, fields, flagsel)
  local acc, flags = {}, {}
  for i = 1, N do
    breathe()
    bd:RestoreToFullHealth()
    maker(bp, bd, p)
    local s = snap(bp)
    for _, f in ipairs(fields) do
      local v = s[f] or 0
      local a = acc[f]
      if not a then a = {min = v, max = v, sum = 0, sum2 = 0}; acc[f] = a end
      if v < a.min then a.min = v end
      if v > a.max then a.max = v end
      a.sum = a.sum + v; a.sum2 = a.sum2 + v * v
    end
    for _, k in ipairs(flagsel) do if s[k] then flags[k] = (flags[k] or 0) + 1 end end
  end
  local row = {flags = flags}
  for _, f in ipairs(fields) do
    local a = acc[f]
    row[f] = {min = a.min, max = a.max, mean = a.sum / N, sd = math.sqrt(math.max(0, a.sum2 / N - (a.sum / N) ^ 2))}
  end
  return row
end
local FIELDS = {"Pain", "ScratchTime", "CutTime", "BleedingTime", "DeepWoundTime", "BiteTime", "BurnTime"}
local FLAGS = {"bleeding", "haveGlass", "haveBullet", "Infected", "deepWounded", "scratched", "Cut", "Burnt", "bitten"}
local MAK = {
  scratch_f = function(bp) bp:setScratched(true, false) end,
  scratch_weapon = function(bp) bp:SetScratchedWeapon(true) end,
  scratch_window = function(bp) bp:SetScratchedWindow(true) end,
  cut = function(bp) bp:setCut(true) end,
  cut_f = function(bp) bp:setCut(true, false) end,
  bite = function(bp) bp:SetBitten(true) end,
  deep = function(bp) bp:generateDeepWound() end,
  deepshard = function(bp) bp:generateDeepShardWound() end,
  bullet = function(bp) bp:damageFromFirearm(10) end,
  burn = function(bp) bp:setBurned() end,
}
local ORDER = {"scratch_f", "scratch_weapon", "scratch_window", "cut", "cut_f", "bite", "deep", "deepshard", "bullet", "burn"}
local p = newp()
local bd = p:getBodyDamage()
for _, mk in ipairs(ORDER) do
  for _, pname in ipairs(PARTS) do
    local row = agg(p, bd, bd:getBodyPart(BodyPartType[pname]), MAK[mk], N, FIELDS, FLAGS)
    row.kind = "draw2"; row.maker = mk; row.part = pname; row.n = N
    ctx.emit(row)
  end
end
-- severity option and healer traits on Hand_L (and Torso_Upper): 600 draws each
for _, sev in ipairs({1, 2, 3}) do
  so:getOptionByName("InjurySeverity"):setValue(sev)
  for _, tr in ipairs({"none", "FAST_HEALER", "SLOW_HEALER", "THICK_SKINNED", "THIN_SKINNED", "RESILIENT", "PRONE_TO_ILLNESS"}) do
    local q = newp(tr ~= "none" and {tr} or nil)
    local qd = q:getBodyDamage()
    for _, mk in ipairs({"scratch_f", "cut_f", "bite", "deep", "bullet", "burn"}) do
      local row = agg(q, qd, qd:getBodyPart(BodyPartType.Hand_L), MAK[mk], 600, FIELDS, FLAGS)
      row.kind = "draw_sev"; row.sev = sev; row.trait = tr; row.maker = mk; row.n = 600
      ctx.emit(row)
    end
  end
end
so:getOptionByName("InjurySeverity"):setValue(2)
-- stitching by doctor level: the stitch time and the infected-wound chance
local function give(q, full) local it = instanceItem(full); q:getInventory():AddItem(it); return it end
for level = 0, 10 do
  local n, lo, hi, sum, inf = 400, 1e9, -1e9, 0, 0
  local ap = {}
  for i = 1, n do
    breathe()
    local q = newp(); q:setPerkLevelDebug(Perks.Doctor, level)
    local bp = q:getBodyDamage():getBodyPart(BodyPartType.Torso_Upper)
    bp:setCut(true)
    local a = ISStitch:new(q, q, give(q, "Base.SutureNeedle"), bp, true)
    a:complete()
    local t = bp:getStitchTime()
    if t < lo then lo = t end
    if t > hi then hi = t end
    sum = sum + t
    if bp:isInfectedWound() then inf = inf + 1 end
  end
  ctx.emit({kind = "stitch", level = level, n = n, min = lo, max = hi, mean = sum / n, infected = inf})
end
ctx.emit({kind = "end"})
