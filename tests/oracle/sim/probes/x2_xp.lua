local ctx = ...
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return v end
local so = getSandboxOptions()
try("multiplier options", function() local t = {} for i = 0, so:getNumOptions() - 1 do local n = so:getOptionByIndex(i):getName() if string.find(n, "Multiplier") and string.find(n, "XP") or string.find(n, "MultiplierConfig") then t[#t+1] = n .. "=" .. tostring(so:getOptionByIndex(i):getValue()) end end return table.concat(t, " ") end)
local p0 = ctx.player()
local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0)
local xp = p:getXp()
try("professions", function() local l = CharacterProfessionDefinition.getProfessions() local t = {} for i = 0, l:size() - 1 do t[#t+1] = tostring(l:get(i):getType()) end return l:size() .. " " .. table.concat(t, ",") end)
local defs = CharacterProfessionDefinition.getProfessions()
local cook
for i = 0, defs:size() - 1 do if tostring(defs:get(i):getType()):find("cook") then cook = defs:get(i) end end
try("cook boosts", function() return tostring(cook:getXpBoosts()) end)
try("setProfessionSkills", function() p:getDescriptor():setProfessionSkills(cook) return tostring(p:getDescriptor():getXPBoostMap()) end)
try("add boosted cooking", function() local b = xp:getXP(Perks.Cooking) xp:AddXP(Perks.Cooking, 100, false, true, false) return xp:getXP(Perks.Cooking) - b end)
try("fast learner", function() p:getCharacterTraits():add(CharacterTrait.FAST_LEARNER) local b = xp:getXP(Perks.Cooking) xp:AddXP(Perks.Cooking, 100, false, true, false) return xp:getXP(Perks.Cooking) - b end)
try("trait set raw", function() return tostring(p:getCharacterTraits():get(CharacterTrait.FAST_LEARNER)) end)
try("option per perk", function() local o = so:getOptionByName("MultiplierConfig.Cooking") return tostring(o:getValue()) .. " " .. tostring(o:asConfigOption():getValueAsString()) end)
