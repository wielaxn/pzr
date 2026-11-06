local ctx = ...
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = tostring(v)})
  return ok and v or nil
end
local p0 = ctx.player()
local function newp() return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0) end
local sm = getScriptManager()
local recipe = sm:getCraftRecipe("SawLogs")
local p = newp()
local xp = p:getXp()
try("award", function() return recipe:getXPAwardCount() .. " " .. tostring(recipe:getXPAward(0):getPerk()) .. " " .. tostring(recipe:getXPAward(0):getAmount()) end)
try("req count", function() return recipe:getRequiredSkillCount() end)
try("Woodwork before", function() return xp:getXP(Perks.Woodwork) end)
try("addXP(p)", function() recipe:addXP(p) return xp:getXP(Perks.Woodwork) end)
try("addXP(p,1)", function() recipe:addXP(p, 1) return xp:getXP(Perks.Woodwork) end)
try("addXP(p,1,true)", function() recipe:addXP(p, 1, true) return xp:getXP(Perks.Woodwork) end)
try("addXP(p,nil)", function() recipe:addXP(p, nil) return xp:getXP(Perks.Woodwork) end)
-- recipe with required skills
local list = sm:getAllCraftRecipes()
local withreq
for i = 0, list:size() - 1 do if list:get(i):getRequiredSkillCount() > 0 then withreq = list:get(i) break end end
try("with req", function() local r = withreq return r:getName() .. " n=" .. r:getRequiredSkillCount() end)
try("req skill 0", function() local s = withreq:getRequiredSkill(0) return tostring(s) end)
try("req skills list", function() local l = withreq:getRequiredSkills() return tostring(l) end)
try("req skills list 0", function() local l = withreq:getRequiredSkills() return tostring(l:get(0)) end)
try("skillRequired field", function() return tostring(withreq.skillRequired) end)
try("hasSkills", function() return tostring(withreq:characterHasRequiredSkills(newp())) end)
-- time dependence on level
local q = newp()
try("time lvl0", function() return recipe:getTime(q) end)
try("time lvl8", function() q:setPerkLevelDebug(Perks.Woodwork, 8) return recipe:getTime(q) .. " lvl=" .. q:getPerkLevel(Perks.Woodwork) end)
local rb = sm:getCraftRecipe("Forge_Spoons")
try("forge time lvl0", function() return rb:getTime(newp()) end)
try("forge time lvl10", function() local c = newp() c:setPerkLevelDebug(Perks.Blacksmith, 10) return rb:getTime(c) end)
-- why can't
local c = newp()
local inv = c:getInventory()
local conts = ArrayList.new() conts:add(inv)
local ins = rb:getInputs()
for i = 0, ins:size() - 1 do try("forge input " .. i, function() return ins:get(i):getOriginalLine() end) end
try("forge tags", function() return tostring(rb:getTags()) end)
try("forge workstation", function() local lg = HandcraftLogic.new(c, nil, nil) lg:setRecipe(rb) return tostring(lg:hasRequiredWorkstation()) .. " range=" .. tostring(lg:isCharacterInRangeOfWorkbench()) end)
try("forge benefit", function() return tostring(rb:requiresSpecificWorkstation()) .. " anysurface=" .. tostring(rb:isAnySurfaceCraft()) .. " inhand=" .. tostring(rb:isInHandCraftCraft()) end)
