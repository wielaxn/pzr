-- s4b: experience multiplier entries (minimum and maximum level): when they apply and when they disappear
local ctx = ...
local p0 = ctx.player()
local function newp() return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0) end
local C = Perks.Cooking
local TOT = { 0, 75, 225, 525, 1275, 2775, 5775, 10275, 16275, 23775, 32775 }
local function level_by_xp(p, L) -- reach level L by experience alone
  p:getXp():AddXP(C, TOT[L + 1], false, false, false)
end
local function factor(p, amount)
  local x = p:getXp(); local b = x:getXP(C); x:AddXP(C, amount, false, true, false); return (x:getXP(C) - b) / amount
end
local out = {}
-- 1: apply gate by experience level (level reached by experience, entry added afterwards)
for _, spec in ipairs({{0, 10}, {3, 7}, {5, 5}, {2, 4}}) do
  local lo, hi = spec[1], spec[2]
  local row = {}
  for L = 0, 10 do
    local p = newp(); p:getXp():setPerkBoost(C, 1)
    level_by_xp(p, L)
    p:getXp():addXpMultiplier(C, 2.0, lo, hi)
    row[#row+1] = string.format("%d:%.2f/%s", p:getPerkLevel(C), factor(p, 1), tostring(p:getXp():getMultiplier(C)))
  end
  ctx.emit({label = "gate by xp level, entry added at each level, min " .. lo .. " max " .. hi, v = table.concat(row, " ")})
end
-- 2: entry present while the level climbs by experience; the entry vanishes?
for _, spec in ipairs({{0, 1}, {0, 2}, {0, 3}, {1, 3}, {0, 10}}) do
  local lo, hi = spec[1], spec[2]
  local p = newp(); p:getXp():setPerkBoost(C, 1); p:getXp():addXpMultiplier(C, 2.0, lo, hi)
  local row = {}
  for L = 1, 6 do
    p:getXp():AddXP(C, TOT[L + 1] - p:getXp():getXP(C), false, false, false)
    row[#row+1] = string.format("L%d:mult=%s", p:getPerkLevel(C), tostring(p:getXp():getMultiplier(C)))
  end
  ctx.emit({label = "climb by plain xp, min " .. lo .. " max " .. hi, v = table.concat(row, " ")})
end
-- 3: climb by boosted xp (the add itself uses the multiplier, then the level rises)
do
  local p = newp(); p:getXp():setPerkBoost(C, 1); p:getXp():addXpMultiplier(C, 2.0, 0, 2)
  local row = {}
  for i = 1, 8 do
    local b = p:getXp():getXP(C); p:getXp():AddXP(C, 50, false, true, false)
    row[#row+1] = string.format("+%.0f lvl%d mult=%s", p:getXp():getXP(C) - b, p:getPerkLevel(C), tostring(p:getXp():getMultiplier(C)))
  end
  ctx.emit({label = "boosted climb, max 2", v = table.concat(row, " | ")})
end
-- 4: the entry and levels set directly (LevelPerk)
do
  local p = newp(); p:getXp():setPerkBoost(C, 1); p:getXp():addXpMultiplier(C, 2.0, 0, 2)
  local row = {}
  for i = 1, 4 do p:LevelPerk(C); row[#row+1] = string.format("lvl%d mult=%s", p:getPerkLevel(C), tostring(p:getXp():getMultiplier(C))) end
  ctx.emit({label = "LevelPerk x4 with max 2", v = table.concat(row, " | ")})
end
-- 5: a negative add (loss) and the lower level; level above the table level
do
  local p = newp(); p:setPerkLevelDebug(C, 5); p:getXp():AddXP(C, 400, false, false, false)
  p:getXp():AddXP(C, -10, false, false, false)
  ctx.emit({label = "level 5 debug, xp 400, add -10", v = "xp=" .. p:getXp():getXP(C) .. " lvl=" .. p:getPerkLevel(C)})
  p:getXp():AddXP(C, 0, false, false, false)
  ctx.emit({label = "then add 0", v = "xp=" .. p:getXp():getXP(C) .. " lvl=" .. p:getPerkLevel(C)})
  local q = newp(); q:setPerkLevelDebug(C, 5); q:getXp():AddXP(C, 400, false, false, false); q:getXp():AddXP(C, 1, false, false, false)
  ctx.emit({label = "level 5 debug, xp 400, add +1", v = "xp=" .. q:getXp():getXP(C) .. " lvl=" .. q:getPerkLevel(C)})
  local r = newp(); r:setPerkLevelDebug(C, 2); r:getXp():AddXP(C, 300, false, false, false)
  ctx.emit({label = "level 2 debug, xp 300 (table 2) add +0", v = "xp=" .. r:getXp():getXP(C) .. " lvl=" .. r:getPerkLevel(C)})
  local s = newp(); s:setPerkLevelDebug(C, 0); s:getXp():AddXP(C, 100, false, false, false); s:getXp():AddXP(C, 600, false, false, false)
  ctx.emit({label = "level 0 debug, +100 then +600 (xp 700 crosses L1, L2, L3 at once)", v = "xp=" .. s:getXp():getXP(C) .. " lvl=" .. s:getPerkLevel(C)})
end
-- 6: event arguments when several levels are crossed at once
do
  local ev = {}
  local function h(pl, perk, lvl, up) ev[#ev+1] = tostring(perk) .. ":" .. tostring(lvl) .. ":" .. tostring(up) end
  Events.LevelPerk.Add(h)
  local p = newp(); p:getXp():AddXP(C, 700, false, false, false)
  ctx.emit({label = "events, +700 from level 0", v = table.concat(ev, " ")}); ev = {}
  p:getXp():AddXP(C, -600, false, false, false)
  ctx.emit({label = "events, -600 (xp 100)", v = table.concat(ev, " ") .. " lvl=" .. p:getPerkLevel(C)}); ev = {}
  Events.LevelPerk.Remove(h)
end
-- 7: AddXP event amount: after boost or before
do
  local got = {}
  local function h(pl, perk, amount) got[#got+1] = tostring(perk) .. ":" .. tostring(amount) end
  Events.AddXP.Add(h)
  local p = newp(); p:getXp():setPerkBoost(C, 3)
  p:getXp():AddXP(C, 100, false, true, false)
  p:getXp():AddXP(C, 100, false, false, false)
  p:getXp():AddXP(C, 100, true, true, false)
  p:getXp():AddXP(C, -50, false, false, false)
  p:getXp():AddXP(C, 0, false, false, false)
  ctx.emit({label = "AddXP event amounts (boost 100 x1.66, plain 100, callLua true boost, -50, 0)", v = table.concat(got, " ")})
  Events.AddXP.Remove(h)
end
ctx.emit({kind = "end"})
