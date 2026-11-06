-- ev6: the query for the minimum water of an evolved recipe: threshold against the container's capacity, fluids that count
local sm = getScriptManager()
local function try(recipeName, amounts, fluids)
  local recipe = sm:getEvolvedRecipe(recipeName)
  local baseFull = tostring(recipe:getBaseItem())
  local rows = {}
  for _, fl in ipairs(fluids) do
    for _, amt in ipairs(amounts) do
      local base = instanceItem(baseFull)
      local r = {fluid = fl[1], amount = amt}
      local ok, e = pcall(function()
        local f = base:getFluidContainer()
        f:Empty()
        for _, part in ipairs(fl[2]) do f:addFluid(Fluid[part[1]], amt * part[2]) end
        r.stored = f:getAmount(); r.cap = f:getCapacity()
        r.has = recipe:hasMinimumWater(base)
      end)
      if not ok then r.err = tostring(e) end
      rows[#rows + 1] = r
    end
  end
  ctx.emit({kind = "ev6", recipe = recipeName, base = baseFull, minWater = recipe:getMinimumWater(), rows = rows})
end
local W = {{"water", {{"Water", 1}}}, {"tainted", {{"TaintedWater", 1}}}, {"beer", {{"Beer", 1}}}, {"water_beer", {{"Water", 0.5}, {"Beer", 0.5}}}, {"water_tainted", {{"Water", 0.5}, {"TaintedWater", 0.5}}}, {"carbonated", {{"CarbonatedWater", 1}}}}
try("Soup", {0.5, 1.2, 1.3, 1.34, 1.35, 1.36, 1.4, 1.5}, W)
try("SoupBucket", {5, 8.9, 9, 9.1, 10}, {W[1]})
try("HotDrinkWhite", {0.05, 0.1, 0.19, 0.2}, W)
try("Stew", {1.35}, W)
try("FruitSalad", {0, 0.1, 0.3}, W)
-- a base that holds no fluid container
do
  local recipe = sm:getEvolvedRecipe("Soup2")
  local base = instanceItem(tostring(recipe:getBaseItem()))
  local ok, r = pcall(function() return recipe:hasMinimumWater(base) end)
  ctx.emit({kind = "ev6_nofluid", ok = ok, has = tostring(r)})
end
ctx.emit({kind = "ev6_done"})
