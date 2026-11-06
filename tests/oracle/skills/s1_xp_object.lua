-- s1: the experience object of a character: levels, multipliers, events, passive flags (local probe; names are not for specs)
local ctx = ...
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
local p0 = ctx.player()
local function newp() return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0) end
local p = newp()
local xp = p:getXp()
-- passive flags and per-level xp for all perks
for i = 0, PerkFactory.PerkList:size() - 1 do
  local pk = PerkFactory.PerkList:get(i)
  ctx.emit({kind = "perk", id = tostring(pk:getType()), passiv = pk:isPassiv(), custom = pk:isCustom(), parent = tostring(pk:getParent()),
    xp1 = pk:getXp1(), xp10 = pk:getXp10(), xpl = pk:getXpForLevel(3), tot3 = pk:getTotalXpForLevel(3)})
end
-- events
local ev = {}
Events.AddXP.Add(function(...) local a = {...} local t = {} for i = 1, select("#", ...) do t[#t+1] = tostring(a[i]) end ev[#ev+1] = "AddXP(" .. table.concat(t, ",") .. ")" end)
Events.LevelPerk.Add(function(...) local a = {...} local t = {} for i = 1, select("#", ...) do t[#t+1] = tostring(a[i]) end ev[#ev+1] = "LevelPerk(" .. table.concat(t, ",") .. ")" end)
local function flush(label) ctx.emit({label = label, events = table.concat(ev, " | ")}) ev = {} end
try("add plain 5arg 100 Cooking", function() xp:AddXP(Perks.Cooking, 100, false, false, false) return xp:getXP(Perks.Cooking) .. " lvl=" .. p:getPerkLevel(Perks.Cooking) end)
flush("events after 5arg add 100")
try("add plain 5arg 5 Cooking", function() xp:AddXP(Perks.Cooking, 5, false, false, false) return xp:getXP(Perks.Cooking) end)
flush("events after small add")
try("add 3arg", function() xp:AddXP(Perks.Cooking, 5) return xp:getXP(Perks.Cooking) end)
flush("events after 3arg")
try("add 2arg-ish noMult", function() xp:AddXPNoMultiplier(Perks.Cooking, 5) return xp:getXP(Perks.Cooking) end)
flush("events after AddXPNoMultiplier")
try("getTotalXp", function() return xp:getTotalXp() end)
try("getLevel", function() return xp:getLevel() end)
try("setXPToLevel", function() xp:setXPToLevel(Perks.Carpentry, 3) return xp:getXP(Perks.Carpentry) .. " lvl=" .. p:getPerkLevel(Perks.Carpentry) end)
flush("events after setXPToLevel")
try("setLevel", function() xp:setLevel(Perks.Carving, 2) return xp:getXP(Perks.Carving) .. " lvl=" .. p:getPerkLevel(Perks.Carving) end)
try("setTotalXP", function() xp:setTotalXP(500) return xp:getTotalXp() end)
try("LevelPerk", function() p:LevelPerk(Perks.Mechanics) return xp:getXP(Perks.Mechanics) .. " lvl=" .. p:getPerkLevel(Perks.Mechanics) end)
flush("events after LevelPerk")
try("LevelPerk again", function() p:LevelPerk(Perks.Mechanics) return xp:getXP(Perks.Mechanics) .. " lvl=" .. p:getPerkLevel(Perks.Mechanics) end)
try("LoseLevel", function() p:LoseLevel(Perks.Mechanics) return xp:getXP(Perks.Mechanics) .. " lvl=" .. p:getPerkLevel(Perks.Mechanics) end)
flush("events after LoseLevel")
try("setPerkLevelDebug 6", function() p:setPerkLevelDebug(Perks.Tailoring, 6) return xp:getXP(Perks.Tailoring) .. " lvl=" .. p:getPerkLevel(Perks.Tailoring) end)
flush("events after setPerkLevelDebug")
try("add after debug level", function() xp:AddXP(Perks.Tailoring, 10, false, false, false) return xp:getXP(Perks.Tailoring) .. " lvl=" .. p:getPerkLevel(Perks.Tailoring) end)
try("perkboost get", function() return tostring(xp:getPerkBoost(Perks.Cooking)) end)
try("perkboost set 2", function() xp:setPerkBoost(Perks.Cooking, 2) return tostring(xp:getPerkBoost(Perks.Cooking)) end)
try("boosted add after setPerkBoost", function() local b = xp:getXP(Perks.Cooking) xp:AddXP(Perks.Cooking, 100, false, true, false) return xp:getXP(Perks.Cooking) - b end)
try("descr boost map", function() return tostring(p:getDescriptor():getXPBoostMap()) end)
-- multiplier map
local q = newp()
local qx = q:getXp()
try("mult default", function() return qx:getMultiplier(Perks.Cooking) end)
try("mult map", function() return tostring(qx:getMultiplierMap()) end)
try("addXpMultiplier 2 min 0 max 5", function() qx:addXpMultiplier(Perks.Cooking, 2.0, 0, 5) return qx:getMultiplier(Perks.Cooking) end)
try("add with boost under mult", function() local b = qx:getXP(Perks.Cooking) qx:AddXP(Perks.Cooking, 100, false, true, false) return qx:getXP(Perks.Cooking) - b end)
try("add noboost under mult", function() local b = qx:getXP(Perks.Cooking) qx:AddXP(Perks.Cooking, 10, false, false, false) return qx:getXP(Perks.Cooking) - b end)
try("mult after level up", function() return qx:getMultiplier(Perks.Cooking) .. " lvl=" .. q:getPerkLevel(Perks.Cooking) end)
try("mult map after", function() return tostring(qx:getMultiplierMap()) end)
ctx.emit({kind = "end"})
