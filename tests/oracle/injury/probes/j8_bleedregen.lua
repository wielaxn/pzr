-- j8: per-update changes of one untouched part (set to 50 so the regeneration shows; all other parts stay at 100 so the character stays alive) and of the
-- wounded parts, when parts bleed. The Neck against other parts. Raw multiplier 4.5.
local MEAS = {"Hand_L", "Foot_L", "UpperArm_L", "Head"}
local function f5(t) local s = {} for i = 1, #t do s[#s + 1] = string.format("%.5f", t[i]) end return table.concat(s, " ") end
local function run(label, wounds, U)
  local row = {kind = "bleedreg", label = label}
  for _, mn in ipairs(MEAS) do
    setm(4.5)
    local p = newp()
    local bd = p:getBodyDamage()
    local wounded = {}
    for _, w in ipairs(wounds) do
      local bp = bd:getBodyPart(BodyPartType[w.part])
      wounded[w.part] = bp
      if w.kind == "cut" then bp:setCut(true) elseif w.kind == "scratch" then bp:setScratched(true, false) elseif w.kind == "deep" then bp:generateDeepWound() elseif w.kind == "bite" then bp:SetBitten(true) end
      if w.b ~= nil then bp:setBleedingTime(w.b) end
      if w.b == 0 then bp:setBleeding(false) end
    end
    local mp = bd:getBodyPart(BodyPartType[mn])
    if not wounded[mn] then
      mp:SetHealth(50)
      local rec, last = {}, mp:getHealth()
      for k = 1, U do p:update(); rec[k] = mp:getHealth() - last; last = mp:getHealth() end
      row[mn] = f5(rec)
    end
    if mn == "Hand_L" then
      local recw, lastw = {}, {}
      for n, bp in pairs(wounded) do recw[n] = {}; lastw[n] = bp:getHealth() end
      -- (the wounded parts were read in the Hand_L run only: a second set of updates would not be a first update)
    end
  end
  ctx.emit(row)
end
-- wounded parts' own steps are read in a separate run per configuration (the first updates, no measured part)
local function own(label, wounds, U)
  setm(4.5)
  local p = newp()
  local bd = p:getBodyDamage()
  local wounded, last, rec = {}, {}, {}
  for _, w in ipairs(wounds) do
    local bp = bd:getBodyPart(BodyPartType[w.part])
    wounded[w.part] = bp
    if w.kind == "cut" then bp:setCut(true) elseif w.kind == "scratch" then bp:setScratched(true, false) elseif w.kind == "deep" then bp:generateDeepWound() elseif w.kind == "bite" then bp:SetBitten(true) end
    if w.b ~= nil then bp:setBleedingTime(w.b) end
    if w.b == 0 then bp:setBleeding(false) end
    last[w.part] = bp:getHealth(); rec[w.part] = {}
  end
  for k = 1, U do
    p:update()
    for n, bp in pairs(wounded) do rec[n][k] = bp:getHealth() - last[n]; last[n] = bp:getHealth() end
  end
  local row = {kind = "ownstep", label = label, mx = gt:getMultiplier()}
  for n, t in pairs(rec) do row[n] = f5(t) end
  ctx.emit(row)
end
local CONFIGS = {
  {"nothing", {}},
  {"cut Torso_Upper b0", {{part = "Torso_Upper", kind = "cut", b = 0}}},
  {"cut Torso_Upper b1", {{part = "Torso_Upper", kind = "cut", b = 1}}},
  {"cut Torso_Upper b4", {{part = "Torso_Upper", kind = "cut", b = 4}}},
  {"cut Torso_Upper b10", {{part = "Torso_Upper", kind = "cut", b = 10}}},
  {"cut Neck b0.5", {{part = "Neck", kind = "cut", b = 0.5}}},
  {"cut Neck b2", {{part = "Neck", kind = "cut", b = 2}}},
  {"cut Neck b6", {{part = "Neck", kind = "cut", b = 6}}},
  {"cut Neck b0", {{part = "Neck", kind = "cut", b = 0}}},
  {"scratch Neck", {{part = "Neck", kind = "scratch"}}},
  {"scratch Torso_Upper", {{part = "Torso_Upper", kind = "scratch"}}},
  {"two scratches", {{part = "Torso_Upper", kind = "scratch"}, {part = "Groin", kind = "scratch"}}},
  {"cut b4 + scratch", {{part = "Torso_Upper", kind = "cut", b = 4}, {part = "Groin", kind = "scratch"}}},
  {"cut b4 + cut b2", {{part = "Torso_Upper", kind = "cut", b = 4}, {part = "Groin", kind = "cut", b = 2}}},
  {"cut b4 + 2 scratches", {{part = "Torso_Upper", kind = "cut", b = 4}, {part = "Groin", kind = "scratch"}, {part = "UpperLeg_L", kind = "scratch"}}},
  {"deep b4", {{part = "Torso_Upper", kind = "deep", b = 4}}},
  {"bite b4", {{part = "Torso_Upper", kind = "bite", b = 4}}},
  {"scratch + cut b0", {{part = "Torso_Upper", kind = "scratch"}, {part = "Groin", kind = "cut", b = 0}}},
}
for _, c in ipairs(CONFIGS) do run(c[1], c[2], 4) end
for _, c in ipairs(CONFIGS) do own(c[1], c[2], 4) end
for _, kind in ipairs({"scratch", "cut", "deep", "bite"}) do
  for _, b in ipairs({0, 1, 5}) do
    if not (kind == "scratch" and b > 0) then own("alone " .. kind .. " b" .. b, {{part = "UpperLeg_R", kind = kind, b = b}}, 3) end
  end
end
own("two bleeding parts, own steps", {{part = "Hand_L", kind = "cut", b = 4}, {part = "UpperLeg_L", kind = "cut", b = 2}}, 4)
own("neck bleeding + hand bleeding", {{part = "Neck", kind = "cut", b = 2}, {part = "Hand_L", kind = "cut", b = 4}}, 4)
