-- Follow-up 4: the shipped crafting action driven from a script (duration, and the whole perform step) -- the first attempt wedged the script when it passed `false` as the manual-input table.
local ctx = ...
local sm = getScriptManager()
local p0 = ctx.player()
local real = p0
local recipe = sm:getCraftRecipe("SawLogs")
local inv = real:getInventory()
inv:AddItem("Base.Log") inv:AddItem("Base.Saw")
local conts = ArrayList.new() conts:add(inv)
local function names(l) local t = {} for i = 0, l:size() - 1 do t[#t + 1] = l:get(i):getFullType() end table.sort(t) return table.concat(t, ",") end
ctx.emit({ kind = "a4", step = "inventory before", v = names(inv:getItems()) })
local ok, action = pcall(function() return ISHandcraftAction:new(real, recipe, conts, nil, nil, {}, nil, nil, 1, 0) end)
ctx.emit({ kind = "a4", step = "new", ok = ok, v = tostring(action) })
if ok and action then
  local okd, dur = pcall(function() return action:getDuration() end)
  ctx.emit({ kind = "a4", step = "getDuration level 0", ok = okd, v = tostring(dur), recipe_time = recipe:getTime(real) })
  real:setPerkLevelDebug(Perks.Woodwork, 6)
  local okd2, dur2 = pcall(function() return action:getDuration() end)
  ctx.emit({ kind = "a4", step = "getDuration Woodwork 6", ok = okd2, v = tostring(dur2), recipe_time = recipe:getTime(real) })
  local x0 = real:getXp():getXP(Perks.Woodwork)
  local oks = pcall(function() action:serverStart() end)
  local okr, errr = pcall(function() action:performRecipe() end)
  ctx.emit({ kind = "a4", step = "serverStart + performRecipe", ok1 = oks, ok2 = okr, err = (not okr) and tostring(errr) or nil, inventory = names(inv:getItems()), xp_gain = real:getXp():getXP(Perks.Woodwork) - x0 })
end
ctx.emit({ kind = "batch_end" })
