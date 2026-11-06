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

local function run(kind, cat, name)
  local rec = { kind = "rec", rk = kind, cat = cat, name = name }
  local recipe = sm:getCraftRecipe(name)
  if recipe == nil then rec.err = "no recipe" ctx.emit(rec) return end
  local p = newPlayer()
  local inv = p:getInventory()
  rec.time_script = recipe:getTime()
  rec.time_char = recipe:getTime(p)
  rec.award = awards(recipe)
  local sk = skills(recipe)
  rec.req = {}
  for _, s in ipairs(sk) do
    rec.req[#rec.req + 1] = tostring(s.perk) .. ":" .. tostring(s.level)
    pcall(function() p:setPerkLevelDebug(s.perk, s.level) end)
  end
  pcall(function() if recipe:needToBeLearn() then p:learnRecipe(recipe:getName()) rec.learned = true end end)
  local conts = ArrayList.new() conts:add(inv)
  rec.notes = provision(p, recipe, conts)
  local logic = freshLogic(p, recipe, conts)
  local before = snapshot(inv)
  local xp0 = xpSnapshot(p)
  rec.before = summarize(before)
  rec.can = logic:canPerformCurrentRecipe()
  local okp, performed = pcall(function() return logic:performCurrentRecipe() end)
  rec.performed = okp and performed or false
  if not okp then rec.perform_err = tostring(performed) end
  local mid = snapshot(inv)
  rec.xp_perform = diff(xp0, xpSnapshot(p))
  rec.inv_perform = diff(summarize(before), summarize(mid))
  local rd = logic:getRecipeData()
  local created = ArrayList.new()
  pcall(function() logic:getCreatedOutputItems(created) end)
  rec.created = {}
  for i = 0, created:size() - 1 do rec.created[#rec.created + 1] = itemState(created:get(i)) end
  pcall(function() rec.consumed = listNames(rd:getAllConsumedItems()) end)
  pcall(function() rec.keep = listNames(rd:getAllKeepInputItems()) end)
  pcall(function() rec.destroy = listNames(rd:getAllDestroyInputItems()) end)
  local okc, errc = pcall(function() rd:luaCallOnCreate(p) end)
  if not okc then rec.oncreate_err = tostring(errc) end
  local okd, errd = pcall(function() rd:processDestroyAndUsedItems(p) end)
  if not okd then rec.process_err = tostring(errd) end
  local after = snapshot(inv)
  rec.inv_process = diff(summarize(mid), summarize(after))
  rec.after = summarize(after)
  -- survivors whose own values changed
  rec.changed = {}
  local idx = {}
  for _, s in ipairs(before) do idx[s.t] = idx[s.t] or {} table.insert(idx[s.t], s) end
  for _, s in ipairs(after) do
    local b = idx[s.t] and table.remove(idx[s.t], 1)
    if b then
      for _, k in ipairs({ "cond", "uses", "hunger", "sharp", "head" }) do
        if b[k] ~= nil and s[k] ~= nil and b[k] ~= s[k] then rec.changed[#rec.changed + 1] = s.t .. "." .. k .. ":" .. tostring(b[k]) .. ">" .. tostring(s[k]) end
      end
    end
  end
  rec.xp_total = diff(xp0, xpSnapshot(p))
  ctx.emit(rec)
end

local lines = ctx.read_lines("pzr_craft_list.txt")
local last_yield = ctx.ms()
for n, line in ipairs(lines) do
  local kind, cat, name = string.match(line, "^(%a+)\t([^\t]*)\t(.+)$")
  if kind and kind ~= "kind" then
    local ok, err = pcall(run, kind, cat, name)
    if not ok then ctx.emit({ kind = "rec", rk = kind, cat = cat, name = name, fatal = tostring(err) }) end
    if ctx.ms() - last_yield > 400 then ctx.tick(1) last_yield = ctx.ms() end
  end
end
ctx.emit({ kind = "batch_end", n = #lines })
