-- s14: statistical: the healing time drawn for a new scratch and a new cut, by trait (N draws each); the draws are made by the engine
local ctx = ...
local p0 = ctx.player()
local function newp() return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0) end
local N = 400
local TRAITS = { "none", "FAST_HEALER", "SLOW_HEALER", "RESILIENT", "PRONE_TO_ILLNESS", "THICK_SKINNED", "THIN_SKINNED", "FAST_HEALER+RESILIENT", "SLOW_HEALER+THIN_SKINNED" }
for _, name in ipairs(TRAITS) do
  local p = newp()
  for t in string.gmatch(name, "[A-Z_]+") do if name ~= "none" then p:getCharacterTraits():add(CharacterTrait[t]) end end
  local bd = p:getBodyDamage()
  local part = bd:getBodyPart(BodyPartType.Hand_L)
  local sum = { scratch = 0, cut = 0, bleed = 0, pain = 0, scratch2 = 0, cut2 = 0, bleed2 = 0, pain2 = 0 }
  local lo, hi = { scratch = 1e9, cut = 1e9 }, { scratch = 0, cut = 0 }
  local n = 0
  for i = 1, N do
    bd:RestoreToFullHealth()
    local ok = pcall(function() part:setScratched(true, false) end)
    if ok then
      local s = part:getScratchTime()
      sum.scratch = sum.scratch + s; sum.scratch2 = sum.scratch2 + s * s
      if s < lo.scratch then lo.scratch = s end; if s > hi.scratch then hi.scratch = s end
      sum.pain = sum.pain + part:getPain()
      bd:RestoreToFullHealth()
      pcall(function() part:setCut(true) end)
      local c, b = part:getCutTime(), part:getBleedingTime()
      sum.cut = sum.cut + c; sum.cut2 = sum.cut2 + c * c; sum.bleed = sum.bleed + b
      if c < lo.cut then lo.cut = c end; if c > hi.cut then hi.cut = c end
      n = n + 1
    end
  end
  local function mean(x) return x / n end
  local function sd(x, x2) return math.sqrt(math.max(0, x2 / n - (x / n) ^ 2)) end
  ctx.emit({kind = "wound", trait = name, n = n, scratch_mean = mean(sum.scratch), scratch_sd = sd(sum.scratch, sum.scratch2), scratch_min = lo.scratch, scratch_max = hi.scratch,
    cut_mean = mean(sum.cut), cut_sd = sd(sum.cut, sum.cut2), cut_min = lo.cut, cut_max = hi.cut, bleed_mean = mean(sum.bleed), pain_mean = mean(sum.pain)})
end
ctx.emit({kind = "end"})
