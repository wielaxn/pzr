-- i13: treatments and healing: same wound (cut 15, bleeding 4, Hand_L) under each treatment for 400 updates at raw 4.5; also wound infection
local U = 400
setm(4.5)
local function give(p, full) local it = instanceItem(full); p:getInventory():AddItem(it); return it end
local function base(extra_traits)
  local p = newp(extra_traits)
  local bd = p:getBodyDamage()
  local bp = bd:getBodyPart(BodyPartType.Hand_L)
  bp:setCut(true); bp:setCutTime(15); bp:setBleedingTime(4); bp:setAdditionalPain(0)
  return p, bd, bp
end
local function measure(label, p, bd, bp, wound)
  local s0 = snap(bp); local g0 = bd:getHealth()
  local snaps = {}
  for k = 1, U do
    breathe(); p:update()
    if k == 100 or k == 200 or k == 400 then local s = snap(bp); s.G = bd:getHealth(); snaps[#snaps + 1] = s end
  end
  local row = {kind = "treat", label = label, s0 = s0, g0 = g0, s100 = snaps[1], s200 = snaps[2], s400 = snaps[3]}
  ctx.emit(row)
end
do local p, bd, bp = base(); measure("none", p, bd, bp) end
for _, life in ipairs({0.5, 1.5, 2, 4}) do
  local p, bd, bp = base(); bp:setBandaged(true, life, false, "Bandage"); measure("bandage life " .. life, p, bd, bp)
end
for _, life in ipairs({2, 4}) do
  local p, bd, bp = base(); bp:setBandaged(true, life, true, "Bandage"); measure("bandage alcohol life " .. life, p, bd, bp)
end
do local p, bd, bp = base(); bp:setBandaged(true, 4, false, "Bandage"); bp:setBandageLife(0); measure("bandage life set 0", p, bd, bp) end
do local p, bd, bp = base(); bp:setStitched(true); bp:setStitchTime(0); measure("stitched flag only", p, bd, bp) end
do
  local p, bd, bp = base(); local n = give(p, "Base.SutureNeedle")
  local a = ISStitch:new(p, p, n, bp, true); a:complete(); measure("stitched by action", p, bd, bp)
end
do local p, bd, bp = base(); bp:setAlcoholLevel(4); measure("alcohol level 4", p, bd, bp) end
do
  local p, bd, bp = base(); local a = ISDisinfect:new(p, p, give(p, "Base.AlcoholWipes"), bp); a:complete(); measure("disinfected by action", p, bd, bp)
end
do local p, bd, bp = base(); bp:setBleeding(false); measure("bleeding flag off", p, bd, bp) end
do local p, bd, bp = base(); bp:SetBleedingStemmed(true); measure("bleeding stemmed", p, bd, bp) end
do local p, bd, bp = base(); bp:SetCauterized(true); measure("cauterized", p, bd, bp) end
for _, tr in ipairs({"FAST_HEALER", "SLOW_HEALER", "RESILIENT", "PRONE_TO_ILLNESS", "THICK_SKINNED", "THIN_SKINNED"}) do
  local p, bd, bp = base({tr}); measure("trait " .. tr, p, bd, bp)
end
do local p, bd, bp = base(); bp:setInfectedWound(true); measure("infected wound flag", p, bd, bp) end
do local p, bd, bp = base(); bp:setWoundInfectionLevel(3); measure("infection level 3", p, bd, bp) end
for _, v in ipairs({0, 0.5, 5}) do
  so:getOptionByName("WoundInfectionFactor"):setValue(v)
  local p, bd, bp = base(); measure("WoundInfectionFactor " .. v, p, bd, bp)
end
so:getOptionByName("WoundInfectionFactor"):setValue(1)
for _, v in ipairs({1, 3}) do
  so:getOptionByName("InjurySeverity"):setValue(v)
  local p, bd, bp = base(); measure("InjurySeverity " .. v, p, bd, bp)
  -- and a new wound under this severity
  local p2 = newp(); local bp2 = p2:getBodyDamage():getBodyPart(BodyPartType.Hand_L); bp2:setCut(true)
  ctx.emit({kind = "severity", v = v, cut = bp2:getCutTime(), bleed = bp2:getBleedingTime(), pain = bp2:getPain()})
end
so:getOptionByName("InjurySeverity"):setValue(2)
-- fracture with a splint
for _, f in ipairs({0, 1, 3, 5}) do
  local p = newp(); local bd = p:getBodyDamage(); local bp = bd:getBodyPart(BodyPartType.LowerLeg_L)
  bp:generateFracture(30); bp:setSplint(true, f)
  measure("fracture splint " .. f, p, bd, bp)
end
do local p = newp(); local bd = p:getBodyDamage(); local bp = bd:getBodyPart(BodyPartType.LowerLeg_L); bp:generateFracture(30); measure("fracture none", p, bd, bp) end
ctx.emit({kind = "end"})
