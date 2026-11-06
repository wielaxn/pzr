-- i12: rates with explicit wound numbers. Each wound on Torso_Upper (or another part) with its timers set by hand, then U updates: loss of part health, of the whole body, fall of each timer, pain
local U = 20
local function mk(kind, t, b, part, extra)
  local p = newp(extra and extra.traits)
  local bd = p:getBodyDamage()
  local bp = bd:getBodyPart(BodyPartType[part])
  if kind == "scratch" then bp:setScratched(true, false); bp:setScratchTime(t)
  elseif kind == "cut" then bp:setCut(true); bp:setCutTime(t)
  elseif kind == "deep" then bp:generateDeepWound(); bp:setDeepWoundTime(t)
  elseif kind == "bite" then bp:SetBitten(true); bp:setBiteTime(t)
  elseif kind == "burn" then bp:setBurned(); bp:setBurnTime(t)
  elseif kind == "fracture" then bp:generateFracture(t)
  elseif kind == "bullet" then bp:damageFromFirearm(10)
  elseif kind == "glass" then bp:setHaveGlass(true)
  elseif kind == "bleed" then bp:setBleeding(true)
  end
  if b then bp:setBleedingTime(b) end
  bp:setAdditionalPain(0)
  return p, bd, bp
end
local function run(label, kind, t, b, part, m, extra)
  setm(m)
  local p, bd, bp = mk(kind, t, b, part, extra)
  if extra and extra.prep then extra.prep(p, bd, bp) end
  local s0 = snap(bp); local g0 = bd:getHealth()
  local pain0 = bp:getPain()
  for _ = 1, U do breathe(); p:update() end
  local s1 = snap(bp)
  local row = {kind = "rate", label = label, wound = kind, t = t, b = b, part = part, m = m, U = U, dH = (s1.Health - s0.Health) / U, dG = (bd:getHealth() - g0) / U, pain0 = pain0, pain1 = bp:getPain(), pstat = stat(p, "PAIN")}
  for _, f in ipairs({"ScratchTime", "CutTime", "DeepWoundTime", "BiteTime", "BurnTime", "FractureTime", "BleedingTime", "StitchTime", "BandageLife", "WoundInfectionLevel", "AlcoholLevel", "AdditionalPain", "Stiffness"}) do
    row["d" .. f] = (s1[f] - s0[f]) / U; row["s0" .. f] = s0[f]
  end
  row.bleeding1 = s1.bleeding; row.deep1 = s1.deepWounded; row.flag_inf = s1.InfectedWound
  ctx.emit(row)
end
for _, m in ipairs({1, 4.5, 9}) do
  for _, t in ipairs({3, 8, 15, 25}) do
    for _, b in ipairs({0, 1, 4, 10}) do
      for _, kind in ipairs({"scratch", "cut", "deep", "bite", "burn"}) do
        run("grid", kind, t, b, "Torso_Upper", m)
      end
    end
  end
end
for _, t in ipairs({5, 15, 30, 60}) do run("grid", "fracture", t, 0, "Torso_Upper", 4.5) end
run("grid", "bullet", 0, 1, "Torso_Upper", 4.5); run("grid", "bullet", 0, 4, "Torso_Upper", 4.5)
run("grid", "glass", 0, 0, "Torso_Upper", 4.5)
run("grid", "bleed", 0, 4, "Torso_Upper", 4.5)
-- other parts for the same wound
for _, part in ipairs(PARTS) do
  run("parts", "cut", 15, 4, part, 4.5)
  run("parts", "scratch", 10, 0, part, 4.5)
  run("parts", "deep", 15, 4, part, 4.5)
end
ctx.emit({kind = "end"})
