-- cw2: tool wear against the Maintenance level and the tool's condition (statistical), then uses taken from drainable inputs (deterministic).
local sm = getScriptManager()
local sqf = freeSquare(true)
local function newp() return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), sqf:getX() + 0.5, sqf:getY() + 0.5, 0) end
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
  logic:setContainers(conts); logic:setRecipe(recipe); logic:autoPopulateInputs()
  return logic
end
local function skillsOf(recipe, p)
  pcall(function()
    local rs = recipe:getRequiredSkills()
    for i = 0, rs:size() - 1 do p:setPerkLevelDebug(rs:get(i):getPerk(), rs:get(i):getLevel()) end
  end)
end
-- provision one craft: returns the list of added items, or nil when an input could not be satisfied. prefer: function(fullType) -> true to pick that candidate first
local function provision(p, recipe, conts, skip, prefer)
  local inv = p:getInventory()
  local inputs = recipe:getInputs()
  local used = {}
  for i = 0, inputs:size() - 1 do
    if i ~= skip then
      local input = inputs:get(i)
      if tostring(input:getResourceType()) == "Item" then
        local amount = math.max(1, math.ceil(input:getIntAmount()))
        local cands = candidatesOf(input)
        if prefer then table.sort(cands, function(a, b) local pa, pb = prefer(a), prefer(b); if pa ~= pb then return pa end return false end) end
        local done = false
        for ci = 1, math.min(#cands, 12) do
          local made = {}
          for n = 1, amount do made[#made + 1] = inv:AddItem(cands[ci]) end
          local ok, sat = pcall(function() return freshLogic(p, recipe, conts):isInputSatisfied(input) end)
          if ok and sat then done = true; used[i] = cands[ci]; break end
          for _, it in ipairs(made) do inv:Remove(it) end
        end
        if not done then return nil end
      end
    end
  end
  return used
end
local function state(it)
  local s = {t = it:getFullType(), cond = it:getCondition()}
  pcall(function() if it:hasHeadCondition() then s.head = it:getHeadCondition() end end)
  pcall(function() if it:IsDrainable() then s.uses = it:getCurrentUses(); s.delta = it:getUseDelta() end end)
  return s
end
local last = ctx.ms()
local function trial(rname, toolFull, level, condFrac, n)
  local recipe = sm:getCraftRecipe(rname)
  local p = newp()
  skillsOf(recipe, p)
  pcall(function() p:setPerkLevelDebug(Perks.Maintenance, level) end)
  pcall(function() if recipe:needToBeLearn() then p:learnRecipe(recipe:getName()) end end)
  local inv = p:getInventory()
  local conts = ArrayList.new(); conts:add(inv)
  local inputs = recipe:getInputs()
  local toolIdx
  for i = 0, inputs:size() - 1 do
    local cs = candidatesOf(inputs:get(i))
    for _, c in ipairs(cs) do if c == toolFull and string.find(inputs:get(i):getOriginalLine(), "mode:keep", 1, true) then toolIdx = i end end
  end
  local res = {n=n, performed=0, drop=0, headdrop=0, level=level, cond=condFrac}
  for k = 1, n do
    inv:removeAllItems()
    local tool = inv:AddItem(toolFull)
    if condFrac < 1 then tool:setCondition(math.max(1, math.floor(tool:getConditionMax() * condFrac))) end
    local used = provision(p, recipe, conts, toolIdx)
    if used then
      local logic = freshLogic(p, recipe, conts)
      local s0 = state(tool)
      local ok, performed = pcall(function() return logic:performCurrentRecipe() end)
      if ok and performed then
        res.performed = res.performed + 1
        local rd = logic:getRecipeData()
        pcall(function() rd:luaCallOnCreate(p) end)
        pcall(function() rd:processDestroyAndUsedItems(p) end)
        local s1 = state(tool)
        if s1.cond < s0.cond then res.drop = res.drop + 1 end
        if s0.head and s1.head and s1.head < s0.head then res.headdrop = res.headdrop + 1 end
        res.cond0 = s0.cond; res.max = tool:getConditionMax(); res.one_in = tool:getConditionLowerChance()
      end
    end
    if ctx.ms() - last > 300 then ctx.tick(1) last = ctx.ms() end
  end
  return res
end
local PAIRS = {
  {"SliceHead", "Base.ButterKnife_Silver", "VeryLight"},
  {"CollectSeeds", "Base.ButterKnife_Silver", "Light"},
  {"CarveTrowel", "Base.SteakKnife", "Plain"},
  {"SawIngotIntoBlocks", "Base.Saw", "Heavy"},
}
for _, pr in ipairs(PAIRS) do
  for _, L in ipairs({0, 3, 6, 10}) do
    ctx.emit({kind="wear", flag=pr[3], recipe=pr[1], tool=pr[2], res=trial(pr[1], pr[2], L, 1.0, 1500)})
  end
  ctx.emit({kind="wear", flag=pr[3], recipe=pr[1], tool=pr[2], res=trial(pr[1], pr[2], 0, 0.5, 1500)})
end
-- drainable inputs: one craft per recipe that has an input a drainable item can satisfy
local drainables = {}
local all = sm:getAllCraftRecipes()
local count = 0
for ri = 0, all:size() - 1 do
  local recipe = all:get(ri)
  local inputs = recipe:getInputs()
  local pick
  for i = 0, inputs:size() - 1 do
    local input = inputs:get(i)
    if tostring(input:getResourceType()) == "Item" then
      for _, c in ipairs(candidatesOf(input)) do
        local ok, it = pcall(instanceItem, c)
        if ok and it and it:IsDrainable() then pick = pick or {idx=i, full=c}; break end
      end
    end
  end
  if pick then
    local p = newp()
    skillsOf(recipe, p)
    pcall(function() if recipe:needToBeLearn() then p:learnRecipe(recipe:getName()) end end)
    local inv = p:getInventory()
    local conts = ArrayList.new(); conts:add(inv)
    local drainFull = pick.full
    local used = provision(p, recipe, conts, nil, function(ft) return ft == drainFull end)
    local row = {kind="drain", recipe=recipe:getName(), line=inputs:get(pick.idx):getOriginalLine(), want=drainFull}
    if used then
      local before = {}
      local items = inv:getItems()
      for i = 0, items:size() - 1 do local it = items:get(i); if it:IsDrainable() then before[#before + 1] = {it=it, t=it:getFullType(), uses=it:getCurrentUses(), delta=it:getUseDelta(), n=it:getCurrentUsesFloat()} end end
      local logic = freshLogic(p, recipe, conts)
      local ok, performed = pcall(function() return logic:performCurrentRecipe() end)
      row.performed = ok and performed
      if ok and performed then
        local rd = logic:getRecipeData()
        pcall(function() rd:luaCallOnCreate(p) end)
        pcall(function() rd:processDestroyAndUsedItems(p) end)
        row.after = {}
        for _, b in ipairs(before) do
          local present = inv:contains(b.it)
          row.after[#row.after + 1] = {t=b.t, uses0=b.uses, delta=b.delta, uses1=present and b.it:getCurrentUses() or -1, present=present}
        end
      end
    end
    ctx.emit(row)
    count = count + 1
    if count % 10 == 0 then ctx.tick(1) end
  end
end
ctx.emit({kind="cw2_done"})
