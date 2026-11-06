-- f4: one litre of every stock fluid drunk by a fresh player: the stat changes and the calorie readings
do
  local spot = OUT[6]
  local STATS = {"HUNGER", "THIRST", "FATIGUE", "BOREDOM", "STRESS", "ENDURANCE", "UNHAPPINESS", "SICKNESS", "INTOXICATION", "POISON", "FOOD_SICKNESS", "PAIN"}
  local all = Fluid.getAllFluids()
  for i = 0, all:size() - 1 do
    local f = all:get(i)
    local name = f:getFluidTypeString()
    for _, amount in ipairs({1.0, 0.1}) do
      local p = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), spot:getX() + 0.5, spot:getY() + 0.5, 0)
      local st = p:getStats()
      for _, n in ipairs({"THIRST", "HUNGER", "FATIGUE", "STRESS", "BOREDOM", "UNHAPPINESS", "ENDURANCE"}) do pcall(function() st:set(CharacterStat[n], n == "ENDURANCE" and 0.5 or 0.8) end) end
      local item = instanceItem("Base.DebugFluid")
      local fc = item:getFluidContainer()
      fc:Empty()
      local added = false
      pcall(function() fc:addFluid(f, amount); added = fc:getAmount() > 0 end)
      local row = {kind = "alldrink", fluid = name, amount = amount, added = added, amount0 = fc:getAmount()}
      local before, cal0 = {}, 0
      for _, n in ipairs(STATS) do pcall(function() before[n] = st:get(CharacterStat[n]) end) end
      pcall(function() cal0 = p:getNutrition():getCalories() end)
      local nut0 = {}
      for _, g in ipairs({"getLipids", "getCarbohydrates", "getProteins"}) do pcall(function() nut0[g] = p:getNutrition()[g](p:getNutrition()) end) end
      pcall(function() p:DrinkFluid(item, 1.0) end)
      row.amount1 = fc:getAmount()
      for _, n in ipairs(STATS) do local ok, v = pcall(function() return st:get(CharacterStat[n]) end); if ok and before[n] and math.abs(v - before[n]) > 1e-9 then row["d_" .. n] = v - before[n] end end
      pcall(function() row.d_cal = p:getNutrition():getCalories() - cal0 end)
      for g, v0 in pairs(nut0) do pcall(function() row["d_" .. g] = p:getNutrition()[g](p:getNutrition()) - v0 end) end
      pcall(function() row.poisonous = f:isPoisonous() end)
      ctx.emit(row)
    end
  end
end
