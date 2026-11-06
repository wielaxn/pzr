-- cw1: tool wear flags of craft recipes (sim.crafting.wear.001). For recipes whose tool input carries a MayDegrade flag: perform N times
-- with a fresh tool, read the tool's condition, head condition and uses before and after the used-items step.
local sm = getScriptManager()
local sqf = freeSquare(true)
local N = tonumber(ctx.cfg.wear_n or "") or 300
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
  logic:setContainers(conts)
  logic:setRecipe(recipe)
  logic:autoPopulateInputs()
  return logic
end
local function state(it)
  local s = {t = it:getFullType(), cond = it:getCondition()}
  pcall(function() if it:hasHeadCondition() then s.head = it:getHeadCondition() end end)
  pcall(function() if it:IsDrainable() then s.uses = it:getCurrentUses() end end)
  return s
end
local RECIPES = {
  {"MayDegradeVeryLight", {"MakeGravy", "MakeWoodenBoxTrap", "SliceHead"}},
  {"MayDegradeLight", {"CarveLongStick", "CutTarp", "CutUpBelt", "CollectSeeds", "FireHardenSpear"}},
  {"MayDegrade", {"CarveTrowel", "MakeStake", "SawOffShotgun"}},
  {"MayDegradeHeavy", {"CarveBucket", "CarveGoblets", "Pierce_Ingot", "SawIngotIntoBlocks"}},
}
local function skillsOf(recipe, p)
  pcall(function()
    local rs = recipe:getRequiredSkills()
    for i = 0, rs:size() - 1 do p:setPerkLevelDebug(rs:get(i):getPerk(), rs:get(i):getLevel()) end
  end)
end
local last = ctx.ms()
for _, grp in ipairs(RECIPES) do
  local flag = grp[1]
  for _, rname in ipairs(grp[2]) do
    local recipe = sm:getCraftRecipe(rname)
    if not recipe then ctx.emit({kind="cw_skip", recipe=rname}) else
      local p = newp()
      skillsOf(recipe, p)
      pcall(function() if recipe:needToBeLearn() then p:learnRecipe(recipe:getName()) end end)
      local inv = p:getInventory()
      local conts = ArrayList.new(); conts:add(inv)
      local inputs = recipe:getInputs()
      -- which input is the tool with the flag
      local toolIdx
      local lines = {}
      for i = 0, inputs:size() - 1 do
        lines[#lines + 1] = inputs:get(i):getOriginalLine()
        if string.find(inputs:get(i):getOriginalLine(), flag, 1, true) and string.find(inputs:get(i):getOriginalLine(), "mode:keep", 1, true) then toolIdx = i end
      end
      if not toolIdx then ctx.emit({kind="cw_skip", recipe=rname, why="no tool with flag", lines=lines}) else
        local tools = candidatesOf(inputs:get(toolIdx))
        for ti = 1, math.min(#tools, 3) do
          local res = {n=0, performed=0, dcond={}, dhead={}, duses={}}
          for k = 1, N do
            inv:removeAllItems()
            local tool = inv:AddItem(tools[ti])
            local okp = true
            local added = {tool}
            for i = 0, inputs:size() - 1 do
              if i ~= toolIdx then
                local input = inputs:get(i)
                if tostring(input:getResourceType()) == "Item" then
                  local amount = math.max(1, math.ceil(input:getIntAmount()))
                  local cands = candidatesOf(input)
                  local done = false
                  for ci = 1, math.min(#cands, 8) do
                    local made = {}
                    for n = 1, amount do made[#made + 1] = inv:AddItem(cands[ci]) end
                    local ok, sat = pcall(function() return freshLogic(p, recipe, conts):isInputSatisfied(input) end)
                    if ok and sat then done = true; break end
                    for _, it in ipairs(made) do inv:Remove(it) end
                  end
                  if not done then okp = false end
                end
              end
            end
            if okp then
              local logic = freshLogic(p, recipe, conts)
              local s0 = state(tool)
              local ok, performed = pcall(function() return logic:performCurrentRecipe() end)
              if ok and performed then
                res.performed = res.performed + 1
                local rd = logic:getRecipeData()
                pcall(function() rd:luaCallOnCreate(p) end)
                pcall(function() rd:processDestroyAndUsedItems(p) end)
                local s1 = state(tool)
                local function bump(t, a, b) if a ~= nil and b ~= nil then local d = tostring(b - a); t[d] = (t[d] or 0) + 1 end end
                bump(res.dcond, s0.cond, s1.cond); bump(res.dhead, s0.head, s1.head); bump(res.duses, s0.uses, s1.uses)
                res.cond0 = s0.cond; res.head0 = s0.head; res.tool_maxcond = tool:getConditionMax(); res.lower_one_in = tool:getConditionLowerChance()
              end
            end
            res.n = res.n + 1
            if ctx.ms() - last > 300 then ctx.tick(1) last = ctx.ms() end
          end
          ctx.emit({kind="cw", flag=flag, recipe=rname, tool=tools[ti], res=res, lines=lines})
        end
      end
    end
  end
end
ctx.emit({kind="cw_done"})
