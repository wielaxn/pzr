-- pf1: landing damage of a character by impact speed, carried load, floor, traits and perk levels (call the landing routine directly).
-- Needs tests/oracle/injury/probes/lib.lua first in the session (newp, breathe, snap, PARTS, ctx helpers). Output: one JSON line per cell.
local function speed_of(h) return math.sqrt(2 * 5.0010414 * h) end
local function sq_name(sq) local f = sq and sq:getFloor(); local s = f and f:getSprite(); return s and s:getName() or "none" end
-- find a square near the bot whose floor name satisfies pred
local function find_square(pred)
  local bx, by = math.floor(bot:getX()), math.floor(bot:getY())
  for r = 2, 25 do
    for dx = -r, r do
      for _, dy in ipairs({-r, r}) do
        local sq = getCell():getGridSquare(bx + dx, by + dy, 0)
        if sq and sq:isFree(false) and pred(sq_name(sq)) then return sq end
      end
    end
  end
  return nil
end
local function mkplayer(sq, traits, perks)
  local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), sq:getX() + 0.5, sq:getY() + 0.5, 0)
  for _, t in ipairs(traits or {}) do p:getCharacterTraits():add(CharacterTrait[t]) end
  for k, v in pairs(perks or {}) do p:setPerkLevelDebug(Perks[k], v) end
  return p
end
local function load_to(p, frac)
  local inv = p:getInventory()
  local mx = inv:getMaxWeight()
  local guard = 0
  while inv:getCapacityWeight() < frac * mx - 0.0001 and guard < 400 do
    inv:AddItem("Base.Hammer"); guard = guard + 1
  end
end
local function wounds(bd)
  local c = {scratch = 0, deep = 0, fracture = 0, stiff = 0, cut = 0, bite = 0}
  for i = 1, #PARTS do
    local bp = bd:getBodyPart(BodyPartType[PARTS[i]])
    if bp:scratched() then c.scratch = c.scratch + 1 end
    if bp:isDeepWounded() then c.deep = c.deep + 1 end
    if bp:getFractureTime() > 0 then c.fracture = c.fracture + 1 end
    if bp:getStiffness() > 0 then c.stiff = c.stiff + 1 end
    if bp:isCut() then c.cut = c.cut + 1 end
  end
  return c
end
local function cell(label, sq, speed, frac, traits, perks, n, prep)
  local red, dead, zero = {}, 0, 0
  local tot = {scratch = 0, deep = 0, fracture = 0, stiff = 0, cut = 0}
  local errs, wmax = nil, 0
  local floorn = sq_name(sq)
  for i = 1, n do
    breathe()
    local p = mkplayer(sq, traits, perks)
    load_to(p, frac)
    if prep then prep(p) end
    local bd = p:getBodyDamage()
    local h0 = bd:getHealth()
    wmax = p:getInventory():getCapacityWeight() / p:getInventory():getMaxWeight()
    local ok, err = pcall(function() p:DoLand(speed) end)
    if not ok then errs = errs or tostring(err) else
      local d = h0 - bd:getHealth()
      red[#red + 1] = d
      if d <= 0.0001 then zero = zero + 1 end
      if p:isDead() or bd:getHealth() <= 0 then dead = dead + 1 end
      local w = wounds(bd)
      for k, v in pairs(w) do if tot[k] then tot[k] = tot[k] + v end end
    end
  end
  table.sort(red)
  local sum = 0; for _, d in ipairs(red) do sum = sum + d end
  local nz, sumnz = 0, 0; for _, d in ipairs(red) do if d > 0.0001 then nz = nz + 1; sumnz = sumnz + d end end
  ctx.emit({kind = "cell", label = label, floor = floorn, speed = speed, frac = frac, loadfrac = wmax, traits = table.concat(traits or {}, "+"), n = n,
            mean = #red > 0 and sum / #red or nil, nonzero = nz, mean_nz = nz > 0 and sumnz / nz or nil, min = red[1], max = red[#red],
            dead = dead, zero = zero, scratch = tot.scratch, deep = tot.deep, fracture = tot.fracture, stiff = tot.stiff, cut = tot.cut, err = errs})
end

local grass = find_square(function(n) return n:find("^blends_natural") ~= nil end)
local other = find_square(function(n) return n:find("^blends_natural") == nil and n ~= "none" end)
ctx.emit({kind = "squares", grass = grass and sq_name(grass) or "none", other = other and sq_name(other) or "none"})
local sq = other or grass
-- thresholds: heights where the classes begin; just under and just over
local H = {0.34, 0.36, 0.49, 0.51, 0.7, 1.0, 1.4, 1.49, 1.51, 2.0, 2.49, 2.51, 3.0, 3.49, 3.51, 4.0, 8.0}
for _, h in ipairs(H) do
  for _, fr in ipairs({0, 0.5, 1.0, 2.0}) do
    cell(string.format("h%.2f_f%.1f", h, fr), sq, speed_of(h), fr, nil, nil, (fr == 1.0) and 80 or 30)
  end
end
-- floor: grass against other, h=1.0, full load
if grass and other then
  cell("floor_grass_h1_f1", grass, speed_of(1.0), 1.0, nil, nil, 120)
  cell("floor_other_h1_f1", other, speed_of(1.0), 1.0, nil, nil, 120)
end
-- traits and perks at h=1.0 and 2.0, full load
for _, h in ipairs({1.0, 2.0}) do
  for _, tr in ipairs({"OBESE", "OVERWEIGHT", "EMACIATED", "VERY_UNDERWEIGHT", "ATHLETIC", "CLUMSY", "GRACEFUL"}) do
    cell(string.format("trait_%s_h%.1f", tr, h), sq, speed_of(h), 1.0, {tr}, nil, 80)
  end
  for _, lv in ipairs({0, 4, 5, 8, 10}) do
    cell(string.format("fitness%d_h%.1f", lv, h), sq, speed_of(h), 1.0, nil, {Fitness = lv}, 80)
    cell(string.format("nimble%d_h%.1f", lv, h), sq, speed_of(h), 1.0, nil, {Nimble = lv}, 80)
  end
end
-- an injured body part multiplies the loss
local function injure(part, how)
  return function(p)
    local bp = p:getBodyDamage():getBodyPart(BodyPartType[part])
    if how == "fracture" then bp:setFractureTime(20) elseif how == "deep" then bp:generateDeepWound() elseif how == "scratch" then bp:setScratched(true, true) end
  end
end
for _, part in ipairs({"Head", "LowerLeg_L", "Foot_R", "ForeArm_L", "Hand_L", "Torso_Upper"}) do
  for _, how in ipairs({"scratch", "deep", "fracture"}) do
    cell(string.format("inj_%s_%s", part, how), sq, speed_of(1.0), 1.0, nil, nil, 60, injure(part, how))
  end
end
ctx.emit({kind = "end"})
