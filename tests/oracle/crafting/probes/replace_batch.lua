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

local function skills(recipe)
  local t = {}
  local ok = pcall(function()
    local rs = recipe:getRequiredSkills()
    for i = 0, rs:size() - 1 do t[#t + 1] = { perk = rs:get(i):getPerk(), level = rs:get(i):getLevel() } end
  end)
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

-- Replace/refill shapes: recipes whose output names an item type that one of their inputs can also be (spec/sim/crafting.md R6/K5 "replace outputs").
-- Records, per recipe, the inventory item by item (type, id, condition, uses) before the perform step, after it and after the used-items step.
local function itemRows(inv)
  local rows = {}
  local items = inv:getItems()
  for i = 0, items:size() - 1 do
    local it = items:get(i)
    local r = it:getFullType() .. "#" .. tostring(it:getID())
    pcall(function() r = r .. ":c" .. tostring(it:getCondition()) end)
    pcall(function() if it:IsDrainable() then r = r .. ":u" .. tostring(it:getCurrentUses()) end end)
    rows[#rows + 1] = r
  end
  table.sort(rows)
  return table.concat(rows, " ")
end

local function run(kind, cat, name)
  local rec = { kind = "rep", rk = kind, cat = cat, name = name }
  local recipe = sm:getCraftRecipe(name)
  if recipe == nil then rec.err = "no recipe" ctx.emit(rec) return end
  local p = newPlayer()
  local inv = p:getInventory()
  local sk = skills(recipe)
  for _, s in ipairs(sk) do pcall(function() p:setPerkLevelDebug(s.perk, s.level) end) end
  pcall(function() if recipe:needToBeLearn() then p:learnRecipe(recipe:getName()) end end)
  local conts = ArrayList.new() conts:add(inv)
  rec.notes = provision(p, recipe, conts)
  -- distinct conditions so that a swap of conditions can be seen
  do
    local items = inv:getItems()
    for i = 0, items:size() - 1 do pcall(function() items:get(i):setCondition(math.max(1, 9 - i)) end) end
  end
  local logic = freshLogic(p, recipe, conts)
  rec.before = itemRows(inv)
  rec.can = logic:canPerformCurrentRecipe()
  local okp, performed = pcall(function() return logic:performCurrentRecipe() end)
  rec.performed = okp and performed or false
  if not okp then rec.perform_err = tostring(performed) end
  rec.after_perform = itemRows(inv)
  local rd = logic:getRecipeData()
  local created = ArrayList.new()
  pcall(function() logic:getCreatedOutputItems(created) end)
  rec.created = {}
  for i = 0, created:size() - 1 do
    local it = created:get(i)
    local r = it:getFullType()
    pcall(function() r = r .. ":c" .. tostring(it:getCondition()) end)
    rec.created[#rec.created + 1] = r
  end
  pcall(function() rec.consumed = listNames(rd:getAllConsumedItems()) end)
  pcall(function() rec.keep = listNames(rd:getAllKeepInputItems()) end)
  pcall(function() rec.destroy = listNames(rd:getAllDestroyInputItems()) end)
  pcall(function() rd:luaCallOnCreate(p) end)
  local okd, errd = pcall(function() rd:processDestroyAndUsedItems(p) end)
  if not okd then rec.process_err = tostring(errd) end
  rec.after_process = itemRows(inv)
  ctx.emit(rec)
end

local lines = ctx.read_lines("pzr_craft_list.txt")
local last_yield = ctx.ms()
for n, line in ipairs(lines) do
  local kind, cat, name = string.match(line, "^(%a+)\t([^\t]*)\t(.+)$")
  if kind and kind ~= "kind" then
    local ok, err = pcall(run, kind, cat, name)
    if not ok then ctx.emit({ kind = "rep", rk = kind, cat = cat, name = name, fatal = tostring(err) }) end
    if ctx.ms() - last_yield > 300 then ctx.tick(1) last_yield = ctx.ms() end
  end
end
ctx.emit({ kind = "end" })
