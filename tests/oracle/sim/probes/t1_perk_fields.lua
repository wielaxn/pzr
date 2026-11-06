-- t1: can a Lua mod change the experience totals of a skill (public fields of the perk object), and does the player's level follow?
local ctx = ...
local gt = getGameTime()
local p0 = ctx.player()
local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0)
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return v end
local perk = PerkFactory.getPerk(Perks.Cooking)
try("total xp level 1", function() return perk:getTotalXpForLevel(1) end)
try("field xp1", function() return perk.xp1 end)
try("xp req multiplier", function() return PerkFactory.PERK_XP_REQ_MULTIPLIER end)
try("set xp1=150", function() perk.xp1 = 150 return perk.xp1 end)
try("total xp level 1 after", function() return perk:getTotalXpForLevel(1) end)
local xp = p:getXp()
try("add 100 xp", function() xp:AddXP(Perks.Cooking, 100, false, false, false) return xp:getXP(Perks.Cooking) .. " level " .. p:getPerkLevel(Perks.Cooking) end)
try("add 60 xp", function() xp:AddXP(Perks.Cooking, 60, false, false, false) return xp:getXP(Perks.Cooking) .. " level " .. p:getPerkLevel(Perks.Cooking) end)
try("restore xp1=75", function() perk.xp1 = 75 return perk.xp1 end)
