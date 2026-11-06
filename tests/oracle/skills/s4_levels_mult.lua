-- s4: level versus experience, perk boost levels, the experience multiplier map (local probe)
local ctx = ...
local p0 = ctx.player()
local function newp() return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0) end
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
local C = Perks.Cooking
-- level and experience are separate counters
local p = newp(); local xp = p:getXp()
try("LevelPerk x3 then xp+level", function() p:LevelPerk(C) p:LevelPerk(C) p:LevelPerk(C) return xp:getXP(C) .. " lvl=" .. p:getPerkLevel(C) end)
try("add 10 (below L1 total) after LevelPerk x3", function() xp:AddXP(C, 10, false, false, false) return xp:getXP(C) .. " lvl=" .. p:getPerkLevel(C) end)
try("add 300 (crosses L2 at 225)", function() xp:AddXP(C, 300, false, false, false) return xp:getXP(C) .. " lvl=" .. p:getPerkLevel(C) end)
try("add 300 more (610, crosses L3 at 525)", function() xp:AddXP(C, 300, false, false, false) return xp:getXP(C) .. " lvl=" .. p:getPerkLevel(C) end)
try("add 700 more (1310 crosses L4 at 1275)", function() xp:AddXP(C, 700, false, false, false) return xp:getXP(C) .. " lvl=" .. p:getPerkLevel(C) end)
try("subtract 1000 (310)", function() xp:AddXP(C, -1000, false, false, false) return xp:getXP(C) .. " lvl=" .. p:getPerkLevel(C) end)
local q = newp(); local qx = q:getXp()
try("setPerkLevelDebug 5 then xp", function() q:setPerkLevelDebug(C, 5) return qx:getXP(C) .. " lvl=" .. q:getPerkLevel(C) end)
try("add 100", function() qx:AddXP(C, 100, false, false, false) return qx:getXP(C) .. " lvl=" .. q:getPerkLevel(C) end)
try("add 300 (xp 400 => level by table 2)", function() qx:AddXP(C, 300, false, false, false) return qx:getXP(C) .. " lvl=" .. q:getPerkLevel(C) end)
try("add 5000 (xp 5400 => level by table 5)", function() qx:AddXP(C, 5000, false, false, false) return qx:getXP(C) .. " lvl=" .. q:getPerkLevel(C) end)
try("add 400 (xp 5800 crosses L6 at 5775)", function() qx:AddXP(C, 400, false, false, false) return qx:getXP(C) .. " lvl=" .. q:getPerkLevel(C) end)
local r = newp(); local rx = r:getXp()
try("setXPToLevel 4", function() rx:setXPToLevel(C, 4) return rx:getXP(C) .. " lvl=" .. r:getPerkLevel(C) end)
try("setLevel 3 via 1 arg", function() rx:setLevel(3) return rx:getXP(C) .. " lvl=" .. r:getPerkLevel(C) end)
try("getPerkLevel from level 10 debug then lose", function() r:setPerkLevelDebug(C, 10) r:LoseLevel(C) return r:getPerkLevel(C) end)
try("LevelPerk at 10", function() r:setPerkLevelDebug(C, 10) r:LevelPerk(C) return r:getPerkLevel(C) end)
try("LoseLevel at 0", function() local z = newp() z:LoseLevel(C) return z:getPerkLevel(C) end)
try("setPerkLevelDebug 11", function() local z = newp() z:setPerkLevelDebug(C, 11) return z:getPerkLevel(C) end)
try("setPerkLevelDebug -1", function() local z = newp() z:setPerkLevelDebug(C, -1) return z:getPerkLevel(C) end)
-- multiplier map semantics
local function factor(player, perk, amount, boost)
  local x = player:getXp(); local b = x:getXP(perk); x:AddXP(perk, amount or 100, false, true, false); return (x:getXP(perk) - b) / (amount or 100)
end
for _, spec in ipairs({{2.0, 0, 5}, {2.0, 3, 7}, {2.0, 2, 2}, {2.0, 5, 3}, {0.0, 0, 10}, {0.5, 0, 10}, {3.0, 0, 10}, {-1.0, 0, 10}}) do
  local m, lo, hi = spec[1], spec[2], spec[3]
  local out = {}
  for L = 0, 10 do
    local pl = newp(); pl:getXp():setPerkBoost(C, 1); pl:getXp():addXpMultiplier(C, m, lo, hi); pl:setPerkLevelDebug(C, L)
    out[#out+1] = string.format("%d:%.3f/%s", L, factor(pl, C, 100), tostring(pl:getXp():getMultiplier(C)))
  end
  ctx.emit({label = "mult " .. m .. " min " .. lo .. " max " .. hi, v = table.concat(out, " ")})
end
-- two entries: replace or stack
local s = newp(); s:getXp():setPerkBoost(C, 1)
s:getXp():addXpMultiplier(C, 2.0, 0, 10); s:getXp():addXpMultiplier(C, 3.0, 0, 10)
ctx.emit({label = "two entries 2 then 3", v = factor(s, C, 100) .. " getMultiplier=" .. tostring(s:getXp():getMultiplier(C))})
-- entry expiry when the level passes max
local e = newp(); e:getXp():setPerkBoost(C, 1); e:getXp():addXpMultiplier(C, 2.0, 0, 1)
ctx.emit({label = "expiry start", v = tostring(e:getXp():getMultiplier(C))})
e:getXp():AddXP(C, 100, false, true, false)   -- 200 xp, crosses L1 (75) not L2 (225)
ctx.emit({label = "expiry after 200 xp (level 1)", v = tostring(e:getXp():getMultiplier(C)) .. " lvl=" .. e:getPerkLevel(C)})
e:getXp():AddXP(C, 100, false, true, false)
ctx.emit({label = "expiry after +200 more (level 2)", v = tostring(e:getXp():getMultiplier(C)) .. " lvl=" .. e:getPerkLevel(C) .. " map=" .. tostring(e:getXp():getMultiplierMap())})
-- multiplier on other perk and plain add; sandbox interplay
local o = newp(); o:getXp():addXpMultiplier(C, 2.0, 0, 10); o:getXp():setPerkBoost(Perks.Woodwork, 1)
ctx.emit({label = "mult only for Cooking; Woodwork factor", v = factor(o, Perks.Woodwork, 100)})
-- the multiplier of the profession boost map: per-level factors
for _, lvl in ipairs({-2, -1, 0, 1, 2, 3, 4, 5, 10}) do
  local pl = newp(); pl:getXp():setPerkBoost(C, lvl)
  ctx.emit({label = "boost level " .. lvl .. " Cooking factor", v = factor(pl, C, 100) .. " Sprinting=" .. (function() local q2 = newp() q2:getXp():setPerkBoost(Perks.Sprinting, lvl) return factor(q2, Perks.Sprinting, 100) end)()})
end
ctx.emit({kind = "end"})
