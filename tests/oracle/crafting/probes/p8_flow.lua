local ctx = ...
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = tostring(v)})
  return ok and v or nil
end
local function names(l) if l == nil then return "nil" end local t = {} for i = 0, l:size() - 1 do t[#t+1] = l:get(i):getFullType() end return table.concat(t, ",") end
local p0 = ctx.player()
local sm = getScriptManager()
local recipe = sm:getCraftRecipe("SliceBaloney")
local function fresh()
  local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0)
  local inv = p:getInventory()
  inv:AddItem("Base.Baloney") inv:AddItem("Base.KitchenKnife")
  local conts = ArrayList.new() conts:add(inv)
  return p, inv, conts
end
-- variant A: logic only, no autopopulate
do
  local p, inv, conts = fresh()
  local logic = HandcraftLogic.new(p, nil, nil)
  logic:setContainers(conts)
  logic:setRecipe(recipe)
  try("A can", function() return tostring(logic:canPerformCurrentRecipe()) end)
  try("A time", function() return recipe:getTime(p) end)
  try("A perform", function() return tostring(logic:performCurrentRecipe()) end)
  try("A inv", function() return names(inv:getItems()) end)
  local items = ArrayList.new()
  try("A created", function() logic:getCreatedOutputItems(items) return names(items) end)
  try("A consumed", function() return names(logic:getRecipeData():getAllConsumedItems()) end)
  try("A xp", function() return p:getXp():getXP(Perks.Cooking) end)
end
-- variant B: through the timed action's own steps
do
  local p, inv, conts = fresh()
  local action = ISHandcraftAction:new(p, recipe, conts, nil, nil, false, nil, nil, 1, 0)
  try("B action", function() return tostring(action) end)
  try("B duration", function() return action:getDuration() end)
  try("B serverStart", function() action:serverStart() return "ok" end)
  try("B can", function() return tostring(action.logic:canPerformCurrentRecipe()) end)
  try("B performRecipe", function() action:performRecipe() return "ok" end)
  try("B inv", function() return names(inv:getItems()) end)
  try("B xp", function() return p:getXp():getXP(Perks.Cooking) end)
end
