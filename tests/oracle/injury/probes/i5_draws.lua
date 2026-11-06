-- i5: statistical: the numbers a new wound starts with, per call and per body part (N draws each), no traits, default sandbox
local N = tonumber(ctx.cfg and ctx.cfg.draws) or 150
local MAKERS = {
  {"scratch_f", function(bp, bd) bp:setScratched(true, false) end},
  {"scratch_t", function(bp, bd) bp:setScratched(true, true) end},
  {"scratch_weapon", function(bp, bd) bp:SetScratchedWeapon(true) end},
  {"scratch_window", function(bp, bd) bp:SetScratchedWindow(true) end},
  {"cut", function(bp, bd) bp:setCut(true) end},
  {"cut_f", function(bp, bd) bp:setCut(true, false) end},
  {"bite", function(bp, bd) bp:SetBitten(true) end},
  {"deep", function(bp, bd) bp:generateDeepWound() end},
  {"deepshard", function(bp, bd) bp:generateDeepShardWound() end},
  {"bullet", function(bp, bd) bp:damageFromFirearm(10) end},
  {"burn", function(bp, bd) bp:setBurned() end},
}
local F = {"Pain", "ScratchTime", "CutTime", "BleedingTime", "DeepWoundTime", "BiteTime", "BurnTime", "FractureTime"}
local p = newp()
local bd = p:getBodyDamage()
for _, m in ipairs(MAKERS) do
  for pi, pname in ipairs(PARTS) do
    local bp = bd:getBodyPart(BodyPartType[pname])
    local acc = {}
    local flags = {bleeding = 0, haveGlass = 0, haveBullet = 0, Infected = 0, bitten = 0, scratched = 0, deepWounded = 0, Cut = 0, Burnt = 0}
    for i = 1, N do
      breathe()
      bd:RestoreToFullHealth()
      pcall(m[2], bp, bd)
      local s = snap(bp)
      for _, f in ipairs(F) do
        local v = s[f] or 0
        local a = acc[f]
        if not a then a = {min = v, max = v, sum = 0, sum2 = 0}; acc[f] = a end
        if v < a.min then a.min = v end
        if v > a.max then a.max = v end
        a.sum = a.sum + v; a.sum2 = a.sum2 + v * v
      end
      for k in pairs(flags) do if s[k] then flags[k] = flags[k] + 1 end end
    end
    local row = {kind = "draw", maker = m[1], part = pname, n = N, flags = flags}
    for _, f in ipairs(F) do
      local a = acc[f]
      row[f] = {min = a.min, max = a.max, mean = a.sum / N, sd = math.sqrt(math.max(0, a.sum2 / N - (a.sum / N) ^ 2))}
    end
    ctx.emit(row)
  end
end
ctx.emit({kind = "end"})
