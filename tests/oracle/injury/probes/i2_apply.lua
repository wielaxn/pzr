-- i2: every way to wound a part from a script: which calls work, and the state each leaves (one trial per call on Hand_L, UpperLeg_L, Torso_Upper, Head)
local function diff(a, b)
  local d = {}
  for k, v in pairs(b) do if a[k] ~= v then d[#d + 1] = k .. "=" .. tostring(a[k]) .. ">" .. tostring(v) end end
  table.sort(d)
  return table.concat(d, " ")
end
local MAKERS = {
  {"setScratched(true,false)", function(bp, bd, p) bp:setScratched(true, false) end},
  {"setScratched(true,true)", function(bp, bd, p) bp:setScratched(true, true) end},
  {"SetScratchedWeapon(true)", function(bp, bd, p) bp:SetScratchedWeapon(true) end},
  {"SetScratchedWindow(true)", function(bp, bd, p) bp:SetScratchedWindow(true) end},
  {"setCut(true)", function(bp, bd, p) bp:setCut(true) end},
  {"setCut(true,false)", function(bp, bd, p) bp:setCut(true, false) end},
  {"SetBitten(true)", function(bp, bd, p) bp:SetBitten(true) end},
  {"generateDeepWound()", function(bp, bd, p) bp:generateDeepWound() end},
  {"generateDeepShardWound()", function(bp, bd, p) bp:generateDeepShardWound() end},
  {"generateBleeding()", function(bp, bd, p) bp:generateBleeding() end},
  {"generateFracture(30)", function(bp, bd, p) bp:generateFracture(30) end},
  {"generateFractureNew(30)", function(bp, bd, p) bp:generateFractureNew(30) end},
  {"generateZombieInfection()", function(bp, bd, p) bp:generateZombieInfection() end},
  {"damageFromFirearm(10)", function(bp, bd, p) bp:damageFromFirearm(10) end},
  {"setBurned()", function(bp, bd, p) bp:setBurned() end},
  {"AddDamage(10)", function(bp, bd, p) bp:AddDamage(10) end},
  {"ReduceHealth(10)", function(bp, bd, p) bp:ReduceHealth(10) end},
  {"SetHealth(50)", function(bp, bd, p) bp:SetHealth(50) end},
  {"setHaveBullet(true,0)", function(bp, bd, p) bp:setHaveBullet(true, 0) end},
  {"setHaveGlass(true)", function(bp, bd, p) bp:setHaveGlass(true) end},
  {"setDeepWounded(true)", function(bp, bd, p) bp:setDeepWounded(true) end},
  {"setBleeding(true)", function(bp, bd, p) bp:setBleeding(true) end},
  {"bd:AddDamage(idx,10)", function(bp, bd, p) bd:AddDamage(bp:getIndex(), 10) end},
  {"bd:SetScratched(idx,true)", function(bp, bd, p) bd:SetScratched(bp:getIndex(), true) end},
  {"bd:SetCut(idx,true)", function(bp, bd, p) bd:SetCut(bp:getIndex(), true) end},
  {"bd:SetBitten(idx,true)", function(bp, bd, p) bd:SetBitten(bp:getIndex(), true) end},
  {"bd:SetBleeding(idx,true)", function(bp, bd, p) bd:SetBleeding(bp:getIndex(), true) end},
  {"bd:SetWounded(idx,true)", function(bp, bd, p) bd:SetWounded(bp:getIndex(), true) end},
  {"bd:AddRandomDamage()", function(bp, bd, p) bd:AddRandomDamage() end},
  {"bd:ReduceGeneralHealth(10)", function(bp, bd, p) bd:ReduceGeneralHealth(10) end},
  {"bd:AddGeneralHealth(10)", function(bp, bd, p) bd:AddGeneralHealth(10) end},
  {"bd:setInfected(true)", function(bp, bd, p) bd:setInfected(true) end},
  {"bd:setInf(true)", function(bp, bd, p) bd:setInf(true) end},
  {"p:Damage / applyDamage", function(bp, bd, p) p:getBodyDamage():getBodyPart(BodyPartType.Hand_L):AddDamage(5) end},
}
for _, pname in ipairs({"Hand_L", "UpperLeg_L", "Torso_Upper", "Head"}) do
  for _, m in ipairs(MAKERS) do
    local p = newp()
    local bd = p:getBodyDamage()
    local bp = bd:getBodyPart(BodyPartType[pname])
    local before = snap(bp)
    local b0 = bodynums(bd)
    local ok, e = pcall(m[2], bp, bd, p)
    local after = snap(bp)
    local b1 = bodynums(bd)
    local ex = {}
    for k, v in pairs(b1) do if b0[k] ~= v then ex[#ex + 1] = k .. "=" .. tostring(b0[k]) .. ">" .. tostring(v) end end
    table.sort(ex)
    ctx.emit({kind = "apply", part = pname, call = m[1], ok = ok, err = (not ok) and tostring(e) or nil, d = diff(before, after), body = table.concat(ex, " "), stats = string.format("pain=%.3f stress=%.5f", stat(p, "PAIN"), stat(p, "STRESS"))})
  end
end
ctx.emit({kind = "end"})
