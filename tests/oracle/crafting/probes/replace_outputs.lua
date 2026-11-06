-- Recipes whose output names an item type that is also an input (spec/sim/crafting.md R6, K5): what the two removal steps and the shipped action do with each input.
-- Run: tests/oracle/crafting/run.sh style, or python3 tools/oracle/sim.py --script tests/oracle/crafting/probes/replace_outputs.lua --id craft_replace2 --bot
local ctx = ...
local sm = getScriptManager()
local p0 = ctx.player()
local function names(l) if l == nil then return "nil" end local t = {} for i = 0, l:size() - 1 do t[#t+1] = l:get(i):getFullType() end return table.concat(t, ",") end
local function try(label, fn) local ok, v = pcall(fn) return ok and v or ("ERR " .. tostring(v)) end
local function inv_list(inv)
  local out = {}
  for i = 0, inv:getItems():size() - 1 do
    local it = inv:getItems():get(i)
    out[#out + 1] = it:getFullType() .. "#" .. tostring(it:getID()) .. (it.getCondition and (":c" .. tostring(it:getCondition())) or "")
  end
  table.sort(out)
  return table.concat(out, " ")
end
local function newp()
  local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0)
  return p, p:getInventory()
end
local function provision(inv, spec)
  local made = {}
  for _, s in ipairs(spec) do
    for n = 1, (s.n or 1) do
      local it = inv:AddItem(s.t)
      if it and s.cond then it:setCondition(s.cond) end
      if it and s.delta then it:setUsedDelta(s.delta) end
      made[#made + 1] = it
    end
  end
  return made
end
local CASES = {
  { name = "ReplaceSmallSawBlade", items = { { t = "Base.SmallSaw", cond = 4 }, { t = "Base.SmallSawblade", cond = 7 } } },
  { name = "ReplaceSmallSawBlade", tag = "two blades", items = { { t = "Base.SmallSaw", cond = 4 }, { t = "Base.SmallSawblade", n = 2, cond = 7 } } },
  { name = "ReplaceHacksawBlade", items = { { t = "Base.Saw", cond = 4 }, { t = "Base.HacksawBlade", cond = 7 } } },
  { name = "ScratchTicket", items = { { t = "Base.ScratchTicket" } } },
  { name = "ScratchTicket", tag = "two tickets", items = { { t = "Base.ScratchTicket", n = 2 } } },
  { name = "GetLongStick", items = { { t = "Base.Broom_BarbedWire", cond = 5 } } },
  { name = "MakeChum", items = { { t = "Base.Sandbag" } } },
  { name = "InsertPropaneBottleIntoLantern", items = { { t = "Base.Lantern_Propane", cond = 4, delta = 0 }, { t = "Base.Propane_Refill", cond = 7 } } },
  { name = "RefillBlowTorch", items = { { t = "Base.BlowTorch", cond = 4, delta = 0.5 }, { t = "Base.PropaneTank", cond = 7 } } },
  { name = "HalveFillet", items = { { t = "Base.FishFillet", cond = 5 }, { t = "Base.KitchenKnife", cond = 7 } } },
}

for _, c in ipairs(CASES) do
  for _, flow in ipairs({ "logic" }) do
    local row = { kind = "rep", recipe = c.name, tag = c.tag, flow = flow }
    local recipe = sm:getCraftRecipe(c.name)
    local p, inv = newp()
    local conts = ArrayList.new() conts:add(inv)
    provision(inv, c.items)
    row.before = inv_list(inv)
    if flow == "logic" then
      local logic = HandcraftLogic.new(p, nil, nil)
      logic:setContainers(conts) logic:setRecipe(recipe) logic:autoPopulateInputs()
      row.can = try("can", function() return tostring(logic:canPerformCurrentRecipe()) end)
      row.perform = try("perform", function() return tostring(logic:performCurrentRecipe()) end)
      row.after_perform = inv_list(inv)
      local rd = logic:getRecipeData()
      row.consumed = names(rd:getAllConsumedItems())
      row.destroy = names(rd:getAllDestroyInputItems())
      local created = ArrayList.new() logic:getCreatedOutputItems(created)
      row.created = names(created)
      row.created_state = {}
      for i = 0, created:size() - 1 do local it = created:get(i) row.created_state[#row.created_state + 1] = it:getFullType() .. ":c" .. tostring(it.getCondition and it:getCondition() or "-") .. (it:IsDrainable() and (":u" .. tostring(it:getCurrentUses())) or "") end
      rd:luaCallOnCreate(p)
      row.process = try("proc", function() rd:processDestroyAndUsedItems(p) return "ok" end)
      row.after_process = inv_list(inv)
      row.process2 = try("proc2", function() rd:processDestroyAndUsedItems(p) return "ok" end)
      row.after_process2 = inv_list(inv)
    else
      local action = ISHandcraftAction:new(p, recipe, conts, nil, nil, false, nil, nil, 1, 0)
      row.start = try("start", function() action:serverStart() return "ok" end)
      row.can = try("can", function() return tostring(action.logic:canPerformCurrentRecipe()) end)
      row.perform = try("performRecipe", function() action:performRecipe() return "ok" end)
      row.after_action = inv_list(inv)
    end
    ctx.emit(row)
  end
end
ctx.emit({ kind = "end" })
