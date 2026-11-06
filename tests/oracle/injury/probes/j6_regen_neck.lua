-- j6: (1) the regeneration of a part with no wound while other parts carry non-bleeding wounds: per-update steps; (2) the Neck with a bleeding time;
-- (3) the two-wound case (per-update steps of both wounded parts and an untouched part).
local T0 = ctx.ms()
setm(4.5)
local function deltas(p, bp, U)
  local out, h = {}, bp:getHealth()
  for k = 1, U do
    p:update()
    local h2 = bp:getHealth()
    out[#out + 1] = h2 - h
    h = h2
  end
  return out
end
local function fmt(t, a, b) local s = {} for i = a, b do s[#s + 1] = string.format("%.5f", t[i]) end return table.concat(s, " ") end
local function mean(t, a, b) local s = 0 for i = a, b do s = s + t[i] end return s / (b - a + 1) end
local OTHERS = {"Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_R", "Torso_Upper", "Torso_Lower", "UpperLeg_L", "UpperLeg_R", "LowerLeg_L"}
local function scratch(bp) bp:setScratched(true, false) end
local function reg(label, measured, prep, m)
  if m then setm(m) end
  local p = newp()
  local bd = p:getBodyDamage()
  local bp = bd:getBodyPart(BodyPartType[measured or "UpperArm_L"])
  bp:SetHealth(50)
  if prep then prep(p, bd) end
  local d = deltas(p, bp, 26)
  ctx.emit({kind = "reg", label = label, measured = measured or "UpperArm_L", m = m or 4.5, first = fmt(d, 1, 5), late = mean(d, 7, 26), last = d[26], nb = bd:getNumPartsBleeding(), inj = moodle(p, "INJURED"), pain = stat(p, "PAIN")})
  setm(4.5)
end
reg("baseline")
for k = 1, 9 do
  reg(k .. " scratches on other parts", nil, function(p, bd) for i = 1, k do scratch(bd:getBodyPart(BodyPartType[OTHERS[i]])) end end)
end
reg("1 scratch time 1", nil, function(p, bd) local w = bd:getBodyPart(BodyPartType.Hand_R); scratch(w); w:setScratchTime(1) end)
reg("1 scratch time 25", nil, function(p, bd) local w = bd:getBodyPart(BodyPartType.Hand_R); scratch(w); w:setScratchTime(25) end)
reg("1 scratch time 0.01", nil, function(p, bd) local w = bd:getBodyPart(BodyPartType.Hand_R); scratch(w); w:setScratchTime(0.01) end)
for _, pn in ipairs({"Hand_R", "Foot_R", "Torso_Lower", "Head", "Neck", "UpperLeg_R"}) do
  reg("1 scratch on " .. pn, nil, function(p, bd) scratch(bd:getBodyPart(BodyPartType[pn])) end)
end
reg("burn 50", nil, function(p, bd) local w = bd:getBodyPart(BodyPartType.Hand_R); w:setBurned(); w:setBurnTime(50) end)
reg("burn 100", nil, function(p, bd) local w = bd:getBodyPart(BodyPartType.Hand_R); w:setBurned(); w:setBurnTime(100) end)
reg("fracture 30", nil, function(p, bd) bd:getBodyPart(BodyPartType.Hand_R):generateFracture(30) end)
reg("fracture 60", nil, function(p, bd) bd:getBodyPart(BodyPartType.Hand_R):generateFracture(60) end)
reg("stitched cut", nil, function(p, bd) local w = bd:getBodyPart(BodyPartType.Hand_R); w:setCut(true); w:setStitched(true) end)
reg("cut, bleeding time 0", nil, function(p, bd) local w = bd:getBodyPart(BodyPartType.Hand_R); w:setCut(true); w:setBleedingTime(0); w:setBleeding(false) end)
reg("cut bandaged", nil, function(p, bd) local w = bd:getBodyPart(BodyPartType.Hand_R); w:setCut(true); w:setBandaged(true, 4, false, "Bandage") end)
reg("deep, bleeding time 0", nil, function(p, bd) local w = bd:getBodyPart(BodyPartType.Hand_R); w:generateDeepWound(); w:setBleedingTime(0); w:setBleeding(false) end)
reg("deep bandaged", nil, function(p, bd) local w = bd:getBodyPart(BodyPartType.Hand_R); w:generateDeepWound(); w:setBandaged(true, 4, false, "Bandage") end)
reg("bite, bleeding time 0", nil, function(p, bd) local w = bd:getBodyPart(BodyPartType.Hand_R); w:SetBitten(true); w:setBleedingTime(0); w:setBleeding(false) end)
reg("bite bandaged", nil, function(p, bd) local w = bd:getBodyPart(BodyPartType.Hand_R); w:SetBitten(true); w:setBandaged(true, 4, false, "Bandage") end)
reg("bullet bleeding 0", nil, function(p, bd) local w = bd:getBodyPart(BodyPartType.Hand_R); w:damageFromFirearm(10); w:setBleedingTime(0); w:setBleeding(false) end)
reg("glass flag", nil, function(p, bd) bd:getBodyPart(BodyPartType.Hand_R):setHaveGlass(true) end)
reg("infected wound flag only", nil, function(p, bd) bd:getBodyPart(BodyPartType.Hand_R):setInfectedWound(true) end)
reg("splinted fracture", nil, function(p, bd) local w = bd:getBodyPart(BodyPartType.Hand_R); w:generateFracture(30); w:setSplint(true, 3) end)
reg("scratch + burn one part", nil, function(p, bd) local w = bd:getBodyPart(BodyPartType.Hand_R); scratch(w); w:setBurned(); w:setBurnTime(50) end)
reg("scratch + burn + fracture one part", nil, function(p, bd) local w = bd:getBodyPart(BodyPartType.Hand_R); scratch(w); w:setBurned(); w:setBurnTime(50); w:generateFracture(30) end)
for _, mp in ipairs({"Hand_L", "Head", "Foot_L", "Torso_Upper"}) do
  reg("1 scratch, measured part " .. mp, mp, function(p, bd) scratch(bd:getBodyPart(BodyPartType.Hand_R)) end)
  reg("3 scratches, measured part " .. mp, mp, function(p, bd) for _, o in ipairs({"Hand_R", "ForeArm_R", "UpperArm_R"}) do scratch(bd:getBodyPart(BodyPartType[o])) end end)
  reg("baseline, measured part " .. mp, mp)
end
for _, m in ipairs({1, 9}) do
  reg("1 scratch", nil, function(p, bd) scratch(bd:getBodyPart(BodyPartType.Hand_R)) end, m)
  reg("3 scratches", nil, function(p, bd) for i = 1, 3 do scratch(bd:getBodyPart(BodyPartType[OTHERS[i]])) end end, m)
end
-- the hunger state together with a wound elsewhere
reg("1 scratch + hunger level 2", nil, function(p, bd) scratch(bd:getBodyPart(BodyPartType.Hand_R)); p:getStats():set(CharacterStat.HUNGER, 0.3) end)
-- (2) the Neck: kinds x bleeding time; 30-update means after the first update; and the whole-body loss
local function neck(kind, b, m, part)
  setm(m)
  local p = newp()
  local bd = p:getBodyDamage()
  local pn = part or "Neck"
  local bp = bd:getBodyPart(BodyPartType[pn])
  if kind == "scratch" then bp:setScratched(true, false) elseif kind == "cut" then bp:setCut(true) elseif kind == "deep" then bp:generateDeepWound() elseif kind == "bite" then bp:SetBitten(true) elseif kind == "burn" then bp:setBurned() elseif kind == "fracture" then bp:generateFracture(30) end
  if b then bp:setBleedingTime(b) end
  local o = bd:getBodyPart(BodyPartType.Hand_L)
  local h0, o0, g0 = bp:getHealth(), o:getHealth(), bd:getHealth()
  local d = deltas(p, bp, 31)
  ctx.emit({kind = "neck", wound = kind, part = pn, b = b, m = m, first = d[1], late = mean(d, 2, 31), bt1 = bp:getBleedingTime(), other = (o:getHealth() - o0) / 31, flag = bp:bleeding(), nb = bd:getNumPartsBleeding(), time = bp:getCutTime() + bp:getDeepWoundTime() + bp:getScratchTime() + bp:getBiteTime()})
  setm(4.5)
end
for _, kind in ipairs({"scratch", "cut", "deep", "bite"}) do
  for _, b in ipairs({0, 0.5, 1, 2, 4, 6, 10, 15, 25}) do
    for _, m in ipairs({4.5, 9}) do neck(kind, b, m) end
  end
end
-- the same grid on Head and Torso_Upper for comparison, cut only
for _, pn in ipairs({"Head", "Torso_Upper", "Hand_L"}) do
  for _, b in ipairs({0, 1, 2, 4, 6, 10, 15, 25}) do neck("cut", b, 4.5, pn) end
end
-- (3) two cuts: per-update steps
local function twocuts(label, a, ba, c, bc, third)
  local p = newp()
  local bd = p:getBodyDamage()
  local A, C, O = bd:getBodyPart(BodyPartType[a]), bd:getBodyPart(BodyPartType[c]), bd:getBodyPart(BodyPartType[third or "Foot_L"])
  A:setCut(true); A:setBleedingTime(ba); C:setCut(true); C:setBleedingTime(bc)
  A:SetHealth(80); C:SetHealth(80); O:SetHealth(80)
  local h = {A:getHealth(), C:getHealth(), O:getHealth()}
  local da, dc, dO = {}, {}, {}
  for k = 1, 12 do
    p:update()
    da[k] = A:getHealth() - h[1]; dc[k] = C:getHealth() - h[2]; dO[k] = O:getHealth() - h[3]
    h = {A:getHealth(), C:getHealth(), O:getHealth()}
  end
  ctx.emit({kind = "two", label = label, a = a, ba = ba, c = c, bc = bc, da = fmt(da, 1, 6), dc = fmt(dc, 1, 6), dO = fmt(dO, 1, 6), a_mean = mean(da, 3, 12), c_mean = mean(dc, 3, 12), o_mean = mean(dO, 3, 12)})
end
twocuts("hand 4 + leg 2", "Hand_L", 4, "UpperLeg_L", 2)
twocuts("hand 4 + hand 2", "Hand_L", 4, "Hand_R", 2)
twocuts("hand 4 + torso 6", "Hand_L", 4, "Torso_Upper", 6)
twocuts("torso 4 + torso_lower 4", "Torso_Upper", 4, "Torso_Lower", 4)
twocuts("hand 4 + head 4", "Hand_L", 4, "Head", 4)
twocuts("hand 1 + leg 1", "Hand_L", 1, "UpperLeg_L", 1)
twocuts("hand 8 + leg 8", "Hand_L", 8, "UpperLeg_L", 8)
twocuts("hand 4 + arm 0.5", "Hand_L", 4, "UpperArm_L", 0.5)
