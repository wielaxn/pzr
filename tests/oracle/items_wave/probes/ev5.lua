-- ev5: evolved recipes: the minimum water (query and addition), the limit on ingredients, usability query
local sm = getScriptManager()
local sqf = freeSquare(true)
local function newp() return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), sqf:getX() + 0.5, sqf:getY() + 0.5, 0) end
local function sig(b)
  local h = 0
  pcall(function() h = b:getHungerChange() end)
  local n = 0
  pcall(function() n = b:getExtraItems():size() end)
  return h * 1000 + n, n
end
local RECIPES = {"Soup", "Stew", "SoupBucket", "Soup2", "HotDrinkWhite", "HotDrink", "FruitSalad", "Salad", "Oatmeal", "Burger", "Hotdog", "Pizza", "Omelette", "Stir fry"}
for _, name in ipairs(RECIPES) do
  local okr, err = pcall(function()
    local recipe = sm:getEvolvedRecipe(name)
    if not recipe then ctx.emit({kind = "ev5_skip", recipe = name}) return end
    local baseFull = tostring(recipe:getBaseItem())
    local row = {kind = "ev5", recipe = name, base = baseFull, maxItems = recipe:getMaxItems(), minWater = recipe:getMinimumWater()}
    -- ingredients the recipe lists
    local items = {}
    pcall(function()
      local pos = recipe:getPossibleItems()
      for i = 0, pos:size() - 1 do items[#items + 1] = tostring(pos:get(i):getFullType()) end
    end)
    row.n_possible = #items
    row.first = items[1]
    -- water levels
    local base = instanceItem(baseFull)
    local fc = nil
    pcall(function() fc = base:getFluidContainer() end)
    row.has_fluid = fc ~= nil
    local wl = {}
    if fc then
      for _, spec in ipairs({{"Water", 0}, {"Water", 0.5}, {"Water", 0.89}, {"Water", 0.9}, {"Water", 0.95}, {"Water", 1.0}, {"Water", 2.0}, {"TaintedWater", 1.0}, {"Beer", 1.0}}) do
        local r = {fluid = spec[1], amount = spec[2]}
        local ok1, e1 = pcall(function()
          fc:Empty()
          if spec[2] > 0 then fc:addFluid(Fluid[spec[1]], spec[2]) end
          r.stored = fc:getAmount(); r.cap = fc:getCapacity()
          r.hasMin = recipe:hasMinimumWater(base)
        end)
        if not ok1 then r.err = tostring(e1) end
        wl[#wl + 1] = r
      end
    end
    row.water = wl
    -- addition with no water at all, and with the minimum
    if #items > 0 then
      local p = newp()
      local acc = {}
      for _, water in ipairs({0, 1.5}) do
        local b2 = instanceItem(baseFull)
        pcall(function() local f = b2:getFluidContainer(); f:Empty(); if water > 0 then f:addFluid(Fluid.Water, math.min(water, f:getCapacity())) end end)
        local ing = nil
        for _, it in ipairs(items) do
          local cand = instanceItem(it)
          if cand:getPoisonPower() <= 0 then ing = it break end
        end
        local h0 = sig(b2)
        local ok2, ret = pcall(function() return recipe:addItem(b2, instanceItem(ing), p) end)
        local h1, n1 = sig(b2)
        acc[#acc + 1] = {water = water, ing = ing, changed = (math.abs(h1 - h0) > 1e-9) or (ok2 and ret ~= nil)}
      end
      row.add_by_water = acc
      -- limit: add up to maxItems + 3 of the first harmless ingredient in turn to a dish with enough water
      local b3 = instanceItem(baseFull)
      pcall(function() local f = b3:getFluidContainer(); f:Empty(); f:addFluid(Fluid.Water, math.min(1.5, f:getCapacity())) end)
      local seq, usable = {}, {}
      local ing = nil
      for _, it in ipairs(items) do if instanceItem(it):getPoisonPower() <= 0 then ing = it break end end
      local cur = b3
      for k = 1, row.maxItems + 3 do
        local item = instanceItem(ing)
        local ex0 = 0
        pcall(function() ex0 = cur:getExtraItems() and cur:getExtraItems():size() or 0 end)
        local okU, u = pcall(function() return recipe:isItemUsableInRecipe(p, item, ex0) end)
        usable[#usable + 1] = okU and (u and 1 or 0) or -1
        local h0 = sig(cur)
        local ok3, ret = pcall(function() return recipe:addItem(cur, item, p) end)
        local h1, n1 = sig(cur)
        local took = (math.abs(h1 - h0) > 1e-9) or (ok3 and ret ~= nil)
        seq[#seq + 1] = took and 1 or 0
        if ok3 and ret ~= nil then cur = ret end
      end
      row.seq = seq; row.usable = usable
    end
    ctx.emit(row)
  end)
  if not okr then ctx.emit({kind = "ev5_err", recipe = name, err = tostring(err)}) end
  ctx.tick(1)
end
ctx.emit({kind = "ev5_done"})
