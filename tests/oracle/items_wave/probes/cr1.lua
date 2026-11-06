-- cr1: census of recipe resource kinds, the shipped crafting action driven step by step, and what decides whether a character receives experience.
local sm = getScriptManager()
local sqf = freeSquare(true)
local function newp() return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), sqf:getX() + 0.5, sqf:getY() + 0.5, 0) end
local function section(name, fn)
  local ok, err = pcall(fn)
  ctx.emit({kind="section", name=name, ok=ok, err=ok and nil or tostring(err)})
end
section("census", function()
  local kinds, examples = {}, {}
  local all = sm:getAllCraftRecipes()
  local function note(tag, name, line)
    kinds[tag] = (kinds[tag] or 0) + 1
    examples[tag] = examples[tag] or {}
    if #examples[tag] < 6 then examples[tag][#examples[tag] + 1] = name .. " :: " .. tostring(line) end
  end
  for ri = 0, all:size() - 1 do
    local r = all:get(ri)
    local ins, outs = r:getInputs(), r:getOutputs()
    for i = 0, ins:size() - 1 do
      local inp = ins:get(i)
      note("in:" .. tostring(inp:getResourceType()), r:getName(), inp:getOriginalLine())
      if inp:isVariableAmount() then note("in:variable", r:getName(), inp:getOriginalLine()) end
    end
    for i = 0, outs:size() - 1 do
      local o = outs:get(i)
      note("out:" .. tostring(o:getResourceType()), r:getName(), o:getOriginalLine())
      if o:getChance() < 1 then note("out:chance", r:getName(), o:getOriginalLine()) end
      if o:isVariableAmount() then note("out:variable", r:getName(), o:getOriginalLine()) end
    end
  end
  ctx.emit({kind="census", n=all:size(), kinds=kinds, examples=examples})
end)

section("action_names", function()
  local names = {}
  for k, v in pairs(ISHandcraftAction) do if type(v) == "function" then names[#names + 1] = k end end
  table.sort(names)
  ctx.emit({kind="action_names", names=names})
end)

local function names(l) local t = {} for i = 0, l:size() - 1 do t[#t + 1] = l:get(i):getFullType() end table.sort(t) return table.concat(t, ",") end
section("action_flow", function()
  local recipe = sm:getCraftRecipe("SawLogs")
  local p = newp()
  p:setPerkLevelDebug(Perks.Woodwork, 0)
  local inv = p:getInventory()
  inv:AddItem("Base.Log"); inv:AddItem("Base.Saw")
  local conts = ArrayList.new(); conts:add(inv)
  local function step(label, fn)
    local ok, v = pcall(fn)
    ctx.emit({kind="act", step=label, ok=ok, v=(type(v) == "number" or type(v) == "boolean") and v or tostring(v), inv=names(inv:getItems()), xp=p:getXp():getXP(Perks.Woodwork)})
  end
  local action = ISHandcraftAction:new(p, recipe, conts, nil, nil, {}, nil, nil, 1, 0)
  step("isValid", function() return action:isValid() end)
  step("start", function() action:start() return "ok" end)
  step("serverStart", function() action:serverStart() return "ok" end)
  step("logic can", function() return action.logic:canPerformCurrentRecipe() end)
  step("logic inputs", function() return tostring(action.logic:getNumberOfInputs()) end)
  step("autopopulate", function() action.logic:autoPopulateInputs() return "ok" end)
  step("logic can2", function() return action.logic:canPerformCurrentRecipe() end)
  step("performRecipe", function() action:performRecipe() return "ok" end)
  step("complete", function() return action:complete() end)
  step("perform", function() action:perform() return "ok" end)
end)

section("action_flow2", function()
  local recipe = sm:getCraftRecipe("SawLogs")
  local p = newp()
  local inv = p:getInventory()
  inv:AddItem("Base.Log"); inv:AddItem("Base.Saw")
  local conts = ArrayList.new(); conts:add(inv)
  local action = ISHandcraftAction:new(p, recipe, conts, nil, nil, {}, nil, nil, 1, 0)
  local logic = action.logic
  local function snapshot(label)
    ctx.emit({kind="act2", step=label, inv=names(inv:getItems()), xp=p:getXp():getXP(Perks.Woodwork), can=tostring(logic and logic:canPerformCurrentRecipe())})
  end
  snapshot("new")
  pcall(function() logic:setRecipe(recipe); logic:setContainers(conts); logic:autoPopulateInputs() end)
  snapshot("populated")
  local ok, e = pcall(function() action:performRecipe() end)
  ctx.emit({kind="act2", step="performRecipe", ok=ok, err=ok and nil or tostring(e), inv=names(inv:getItems()), xp=p:getXp():getXP(Perks.Woodwork)})
  local ok2, e2 = pcall(function() action:complete() end)
  ctx.emit({kind="act2", step="complete", ok=ok2, err=ok2 and nil or tostring(e2), inv=names(inv:getItems()), xp=p:getXp():getXP(Perks.Woodwork)})
end)

-- experience: a script-made character receives nothing; what if it carries the connected character's online id?
section("xp_id", function()
  local recipe = sm:getCraftRecipe("SawLogs")
  local function run(label, prep)
    local p = newp()
    prep(p)
    p:setPerkLevelDebug(Perks.Woodwork, 0)
    local inv = p:getInventory()
    inv:AddItem("Base.Log"); inv:AddItem("Base.Saw")
    local conts = ArrayList.new(); conts:add(inv)
    local logic = HandcraftLogic.new(p, nil, nil)
    logic:setContainers(conts); logic:setRecipe(recipe); logic:autoPopulateInputs()
    local xb0, xp0 = bot:getXp():getXP(Perks.Woodwork), p:getXp():getXP(Perks.Woodwork)
    local ok, res = pcall(function() return logic:performCurrentRecipe() end)
    ctx.emit({kind="xp_id", label=label, performed=tostring(res), bot_gain=bot:getXp():getXP(Perks.Woodwork) - xb0, p_gain=p:getXp():getXP(Perks.Woodwork) - xp0, p_online=tostring(pcall(function() return p:getOnlineID() end) and p:getOnlineID()), bot_online=bot:getOnlineID()})
  end
  run("plain", function(p) end)
  run("bot_online_id", function(p) p:setOnlineID(bot:getOnlineID()) end)
  run("other_online_id", function(p) p:setOnlineID(30000) end)
  run("local_flag", function(p) pcall(function() p:setLocal(true) end) end)
  run("bot", function(p) end)
  -- the connected character itself, for reference
  local inv = bot:getInventory(); inv:AddItem("Base.Log"); inv:AddItem("Base.Saw")
  local conts = ArrayList.new(); conts:add(inv)
  local logic = HandcraftLogic.new(bot, nil, nil)
  logic:setContainers(conts); logic:setRecipe(recipe); logic:autoPopulateInputs()
  local x0 = bot:getXp():getXP(Perks.Woodwork)
  local ok, res = pcall(function() return logic:performCurrentRecipe() end)
  ctx.emit({kind="xp_id", label="connected", performed=tostring(res), gain=bot:getXp():getXP(Perks.Woodwork) - x0})
end)
ctx.emit({kind="cr1_done"})
