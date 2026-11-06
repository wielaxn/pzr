-- Crafting sample runner (spec/sim/crafting.md). Data file pzr_craft_list.txt (tsv: kind, category, name; --data pzr_craft_list.txt=...).
-- For each recipe: a fresh script-made player gets the skills the recipe requires and, for every item input, a stock item that satisfies
-- it; the recipe is performed through the executor calls the shipped crafting action uses; one `rec` line per recipe records what changed.
local ctx = ...
local sm = getScriptManager()
local p0 = ctx.player()
local MAX_CANDIDATES = 8

local function listNames(l)
  local t = {}
  if l == nil then return t end
  for i = 0, l:size() - 1 do t[#t + 1] = l:get(i):getFullType() end
  return t
end
local function countByType(items)
  local m = {}
  for i = 0, items:size() - 1 do local ft = items:get(i):getFullType() m[ft] = (m[ft] or 0) + 1 end
  return m
end
local function itemState(it)
  local s = { t = it:getFullType() }
  pcall(function() s.cond = it:getCondition() end)
  pcall(function() if it.getCurrentUses and it:IsDrainable() then s.uses = it:getCurrentUses() end end)
  pcall(function() if it:isFood() then s.hunger = it:getHungerChange() s.age = it:getAge() s.cooked = it:isCooked() end end)
  pcall(function() if it.getSharpness then s.sharp = it:getSharpness() end end)
  pcall(function() if it.getHeadCondition and it:hasHeadCondition() then s.head = it:getHeadCondition() end end)
  return s
end
local function snapshot(inv)
  local out = {}
  local items = inv:getItems()
  for i = 0, items:size() - 1 do out[#out + 1] = itemState(items:get(i)) end
  return out
end
local function summarize(snap)
  local m = {}
  for _, s in ipairs(snap) do m[s.t] = (m[s.t] or 0) + 1 end
  return m
end

local perks = {}
do
  local pl = PerkFactory.PerkList
  for i = 0, pl:size() - 1 do perks[#perks + 1] = pl:get(i) end
end
local function xpSnapshot(p)
  local m, xp = {}, p:getXp()
  for _, pk in ipairs(perks) do
    local ok, v = pcall(function() return xp:getXP(pk:getType()) end)
    if ok and v and v ~= 0 then m[tostring(pk:getType())] = v end
  end
  return m
end
local function diff(a, b)
  local d = {}
  for k, v in pairs(b) do if (a[k] or 0) ~= v then d[k] = v - (a[k] or 0) end end
  for k, v in pairs(a) do if b[k] == nil then d[k] = -v end end
  return d
end

local skillErr = nil
local function skills(recipe)
  local t = {}
  local ok, err = pcall(function()
    for i = 0, recipe:getRequiredSkillCount() - 1 do
      local rsk = recipe:getRequiredSkill(i)
      t[#t + 1] = { perk = rsk:getPerk(), level = rsk:getLevel() }
    end
  end)
  if not ok then skillErr = tostring(err) end
  return t
end
local function awards(recipe)
  local t = {}
  pcall(function()
    for i = 0, recipe:getXPAwardCount() - 1 do
      local a = recipe:getXPAward(i)
      t[#t + 1] = tostring(a:getPerk()) .. ":" .. tostring(a:getAmount())
    end
  end)
  return t
end

local function newPlayer()
  local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0)
  return p
end

local function candidatesOf(input)
  local out, seen = {}, {}
  local items = input:getItems()
  for i = 0, items:size() - 1 do local ft = items:get(i) if not seen[ft] then seen[ft] = true out[#out + 1] = ft end end
  if #out == 0 then
    local pos = input:getPossibleInputItems()
    for i = 0, pos:size() - 1 do
      local ft = pos:get(i):getFullName()
      if not seen[ft] then seen[ft] = true out[#out + 1] = ft end
    end
  end
  return out
end

local function freshLogic(p, recipe, conts)
  local logic = HandcraftLogic.new(p, nil, nil)
  logic:setContainers(conts)
  logic:setRecipe(recipe)
  logic:autoPopulateInputs()
  return logic
end

local function provision(p, recipe, conts)
  local inv = p:getInventory()
  local notes = {}
  local inputs = recipe:getInputs()
  for i = 0, inputs:size() - 1 do
    local input = inputs:get(i)
    local rt = tostring(input:getResourceType())
    local line = input:getOriginalLine()
    if rt ~= "Item" then
      notes[#notes + 1] = "input " .. i .. " is " .. rt
    else
      local amount = math.max(1, math.ceil(input:getIntAmount()))
      local cands = candidatesOf(input)
      local done = false
      for ci = 1, math.min(#cands, MAX_CANDIDATES) do
        local added = {}
        for n = 1, amount do local it = inv:AddItem(cands[ci]) if it then added[#added + 1] = it end end
        local ok, sat = pcall(function() return freshLogic(p, recipe, conts):isInputSatisfied(input) end)
        if ok and sat then done = true notes[#notes + 1] = "input " .. i .. " <- " .. cands[ci] .. " x" .. #added break end
        for _, it in ipairs(added) do inv:Remove(it) end
      end
      if not done then notes[#notes + 1] = "input " .. i .. " not satisfied (" .. #cands .. " candidates): " .. tostring(line) end
    end
  end
  return notes
end


-- ---- follow-up: skill level, can-perform diagnostics, time sweep, XP
local function setLevels(p, list, drop)
  for i, s in ipairs(list) do
    local lvl = s.level
    if drop and i == 1 then lvl = math.max(0, lvl - 1) end
    pcall(function() p:setPerkLevelDebug(s.perk, lvl) end)
  end
end
local function flags(logic, recipe)
  local f = {}
  local function b(name, fn) local ok, v = pcall(fn) if ok then f[name] = v end end
  b("avail", function() return logic:isRecipeAvailableForCharacter(recipe) end)
  b("valid", function() return logic:isValidRecipeForCharacter(recipe) end)
  b("charcan", function() return logic:canCharacterPerformRecipe(recipe) end)
  b("workstation", function() return logic:hasRequiredWorkstation() end)
  b("range", function() return logic:isCharacterInRangeOfWorkbench() end)
  b("allsat", function() return logic:areAllInputItemsSatisfied() end)
  b("specific", function() return recipe:requiresSpecificWorkstation() end)
  b("anysurface", function() return recipe:isAnySurfaceCraft() end)
  b("inhand", function() return recipe:isInHandCraftCraft() end)
  b("floor", function() return recipe:isCanBeDoneFromFloor() end)
  b("hasSkills", function() return recipe:characterHasRequiredSkills(logic:getPlayer()) end)
  return f
end
local function attempt(recipe, name, cat, variant, levels, drop)
  local rec = { kind = "sk", name = name, cat = cat, variant = variant }
  local p = newPlayer()
  local inv = p:getInventory()
  setLevels(p, levels, drop)
  rec.skillErr = skillErr
  rec.levels = {}
  for _, s in ipairs(levels) do rec.levels[#rec.levels + 1] = tostring(s.perk) .. ":" .. tostring(s.level) .. "=" .. tostring(p:getPerkLevel(s.perk)) end
  pcall(function() if recipe:needToBeLearn() then p:learnRecipe(recipe:getName()) end end)
  local conts = ArrayList.new() conts:add(inv)
  rec.notes = provision(p, recipe, conts)
  local logic = freshLogic(p, recipe, conts)
  rec.flags = flags(logic, recipe)
  rec.can = logic:canPerformCurrentRecipe()
  local xp0 = xpSnapshot(p)
  local ok, performed = pcall(function() return logic:performCurrentRecipe() end)
  rec.performed = ok and performed or false
  pcall(function() logic:getRecipeData():luaCallOnCreate(p) end)
  pcall(function() logic:getRecipeData():processDestroyAndUsedItems(p) end)
  rec.xp = diff(xp0, xpSnapshot(p))
  rec.time = recipe:getTime(p)
  ctx.emit(rec)
end

local lines = ctx.read_lines("pzr_craft_list.txt")
local last_yield = ctx.ms()
local function yield() if ctx.ms() - last_yield > 400 then ctx.tick(1) last_yield = ctx.ms() end end
local timelist = {}
for _, line in ipairs(lines) do
  local kind, cat, name = string.match(line, "^(%a+)\t([^\t]*)\t(.+)$")
  if kind and kind ~= "kind" then
    local recipe = sm:getCraftRecipe(name)
    if recipe then
      local lv = skills(recipe)
      if #lv > 0 then
        local ok1, e1 = pcall(attempt, recipe, name, cat, "exact", lv, false)
        if not ok1 then ctx.emit({ kind = "sk", name = name, variant = "exact", fatal = tostring(e1) }) end
        local ok2, e2 = pcall(attempt, recipe, name, cat, "below", lv, true)
        if not ok2 then ctx.emit({ kind = "sk", name = name, variant = "below", fatal = tostring(e2) }) end
      else
        local ok1, e1 = pcall(attempt, recipe, name, cat, "none", lv, false)
        if not ok1 then ctx.emit({ kind = "sk", name = name, variant = "none", fatal = tostring(e1) }) end
      end
      if #lv > 0 or #awards(recipe) > 0 then timelist[#timelist + 1] = { recipe = recipe, name = name } end
    end
    yield()
  end
end

-- time sweep: 14 recipes spaced over those with a skill or an award; every level 0..10 for all their skills together and for each skill alone
local picks = {}
local want = 14
for i = 1, want do local t = timelist[math.max(1, math.floor((i - 1) * (#timelist - 1) / (want - 1)) + 1)] picks[#picks + 1] = t end
for _, t in ipairs(picks) do
  local recipe = t.recipe
  local perksOf = {}
  for _, s in ipairs(skills(recipe)) do perksOf[#perksOf + 1] = { tag = "req", perk = s.perk } end
  pcall(function() for i = 0, recipe:getXPAwardCount() - 1 do perksOf[#perksOf + 1] = { tag = "award", perk = recipe:getXPAward(i):getPerk() } end end)
  local modes = { { name = "all", which = perksOf } }
  for _, po in ipairs(perksOf) do modes[#modes + 1] = { name = po.tag .. ":" .. tostring(po.perk), which = { po } } end
  for _, m in ipairs(modes) do
    local row = { kind = "time", name = t.name, mode = m.name, script = recipe:getTime(), t = {} }
    for lvl = 0, 10 do
      local p = newPlayer()
      for _, po in ipairs(m.which) do pcall(function() p:setPerkLevelDebug(po.perk, lvl) end) end
      row.t[#row.t + 1] = recipe:getTime(p)
    end
    ctx.emit(row)
    yield()
  end
end

-- experience: the connected player of the bot (a real player of the server)
local function perkXp(pl) return xpSnapshot(pl) end
local real = p0
local award_recipes = {}
for _, t in ipairs(timelist) do if #awards(t.recipe) > 0 then award_recipes[#award_recipes + 1] = t end end
for _, t in ipairs(award_recipes) do
  local x0 = perkXp(real)
  local okx = pcall(function() t.recipe:addXP(real) end)
  ctx.emit({ kind = "xp", step = "addXP(real player)", name = t.name, award = awards(t.recipe), ok = okx, diff = diff(x0, perkXp(real)) })
  yield()
end
do
  local x0 = perkXp(real)
  pcall(function() real:getXp():AddXP(Perks.Woodwork, 5, false, true, false) end)
  ctx.emit({ kind = "xp", step = "AddXP(Woodwork, 5, false, true, false) on the real player", diff = diff(x0, perkXp(real)) })
  x0 = perkXp(real)
  pcall(function() real:getXp():AddXP(Perks.Woodwork, 5, false, false, false) end)
  ctx.emit({ kind = "xp", step = "AddXP(Woodwork, 5, false, false, false) on the real player", diff = diff(x0, perkXp(real)) })
end
ctx.tick(3)
-- the executor with the real player, inputs given, then the award
do
  local recipe = sm:getCraftRecipe("SawLogs")
  local inv = real:getInventory()
  local conts = ArrayList.new() conts:add(inv)
  local notes = provision(real, recipe, conts)
  local logic = freshLogic(real, recipe, conts)
  local z0 = perkXp(real)
  local okp, perf = pcall(function() return logic:performCurrentRecipe() end)
  pcall(function() logic:getRecipeData():luaCallOnCreate(real) end)
  pcall(function() logic:getRecipeData():processDestroyAndUsedItems(real) end)
  ctx.emit({ kind = "xp", step = "executor with the real player (SawLogs)", notes = notes, performed = okp and perf, diff = diff(z0, perkXp(real)) })
  ctx.tick(3)
  ctx.emit({ kind = "xp", step = "executor, 3 updates later", diff = diff(z0, perkXp(real)) })
end
ctx.emit({ kind = "batch_end" })
