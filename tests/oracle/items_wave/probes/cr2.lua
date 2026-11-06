-- cr2: recipe inheritance flags (condition, food age, cooked, uses, sharpness, head condition) and variable-amount inputs.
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
local function provision(p, recipe, conts, extra)
  local inv = p:getInventory()
  local inputs = recipe:getInputs()
  local used = {}
  for i = 0, inputs:size() - 1 do
    local input = inputs:get(i)
    if tostring(input:getResourceType()) == "Item" then
      local amount = math.max(1, math.ceil(input:getIntAmount()))
      if input:isVariableAmount() then amount = extra or amount end
      local cands = candidatesOf(input)
      local done = false
      for ci = 1, math.min(#cands, 12) do
        local made = {}
        for n = 1, amount do made[#made + 1] = inv:AddItem(cands[ci]) end
        local ok, sat = pcall(function() return freshLogic(p, recipe, conts):isInputSatisfied(input) end)
        if ok and sat then done = true; used[i] = {full=cands[ci], items=made}; break end
        for _, it in ipairs(made) do inv:Remove(it) end
      end
      if not done then return nil end
    end
  end
  return used
end
local function setState(it, k)
  local s = {}
  pcall(function() if it:getConditionMax() > 1 then it:setCondition(math.max(1, math.floor(it:getConditionMax() * (0.4 + 0.1 * (k % 4))))) end end)
  pcall(function() if it:isFood() then it:setAge(1.5 + k); it:setCooked(k % 2 == 0) end end)
  pcall(function() if it:IsDrainable() then it:setCurrentUses(math.max(1, math.floor(it:getMaxUses() * 0.5))) end end)
  pcall(function() if it.setSharpness then it:setSharpness(0.3 + 0.1 * k) end end)
  pcall(function() if it:hasHeadCondition() then it:setHeadCondition(math.max(1, math.floor(it:getHeadConditionMax() * 0.5))) end end)
  return s
end
local function read(it)
  local s = {t = it:getFullType()}
  pcall(function() s.cond = it:getCondition(); s.cmax = it:getConditionMax() end)
  pcall(function() if it:isFood() then s.age = it:getAge(); s.cooked = it:isCooked(); s.burnt = it:isBurnt() end end)
  pcall(function() if it:IsDrainable() then s.uses = it:getCurrentUses(); s.maxuses = it:getMaxUses() end end)
  pcall(function() if it.getSharpness then s.sharp = it:getSharpness() end end)
  pcall(function() if it:hasHeadCondition() then s.head = it:getHeadCondition() end end)
  return s
end
local all = sm:getAllCraftRecipes()
local last = ctx.ms()
local count = 0
for ri = 0, all:size() - 1 do
  local recipe = all:get(ri)
  local inputs = recipe:getInputs()
  local flagged, variable = false, false
  local lines = {}
  for i = 0, inputs:size() - 1 do
    local ln = inputs:get(i):getOriginalLine()
    lines[#lines + 1] = ln
    if string.find(ln, "Inherit", 1, true) and not (string.find(ln, "InheritFavorite", 1, true) and not string.find(ln, "InheritCondition", 1, true) and not string.find(ln, "InheritFood", 1, true) and not string.find(ln, "InheritUses", 1, true) and not string.find(ln, "InheritSharp", 1, true) and not string.find(ln, "InheritHead", 1, true) and not string.find(ln, "InheritCooked", 1, true)) then flagged = true end
    if inputs:get(i):isVariableAmount() then variable = true end
  end
  if flagged or variable then
    local amounts = variable and {3, 7, 20, 25} or {0}
    for _, amt in ipairs(amounts) do
      local p = newp(); skillsOf(recipe, p)
      pcall(function() if recipe:needToBeLearn() then p:learnRecipe(recipe:getName()) end end)
      local inv = p:getInventory()
      local conts = ArrayList.new(); conts:add(inv)
      local used = provision(p, recipe, conts, amt > 0 and amt or nil)
      local row = {kind="inh", recipe=recipe:getName(), lines=lines, amt=amt}
      if used then
        local k = 0
        local before = {}
        for i, u in pairs(used) do for _, it in ipairs(u.items) do k = k + 1; setState(it, k) end end
        for i, u in pairs(used) do row["in" .. i] = {line=lines[i + 1], n=#u.items, state=read(u.items[1]), all=(function() local t = {} for _, it in ipairs(u.items) do t[#t + 1] = read(it) end return t end)()} end
        local logic = freshLogic(p, recipe, conts)
        local ok, performed = pcall(function() return logic:performCurrentRecipe() end)
        row.performed = ok and performed
        if ok and performed then
          local created = ArrayList.new()
          pcall(function() logic:getCreatedOutputItems(created) end)
          row.created = {}
          for i = 0, created:size() - 1 do row.created[#row.created + 1] = read(created:get(i)) end
          local rd = logic:getRecipeData()
          pcall(function() rd:luaCallOnCreate(p) end)
          pcall(function() rd:processDestroyAndUsedItems(p) end)
          row.created_after = {}
          for i = 0, created:size() - 1 do row.created_after[#row.created_after + 1] = read(created:get(i)) end
          row.left = {}
          local items = inv:getItems()
          for i = 0, items:size() - 1 do row.left[#row.left + 1] = items:get(i):getFullType() end
        end
      end
      ctx.emit(row)
      count = count + 1
      if count % 8 == 0 then ctx.tick(1) end
    end
  end
end
ctx.emit({kind="cr2_done", n=count})
