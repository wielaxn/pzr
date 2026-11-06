local ctx = ...
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = tostring(v)})
  return ok and v or nil
end
local p0 = ctx.player()
local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0)
local sm = getScriptManager()
local list = sm:getAllCraftRecipes()
try("count", function() return list:size() end)
try("first names", function() local t = {} for i = 0, 7 do t[#t+1] = list:get(i):getName() .. "|" .. list:get(i):getCategory() end return table.concat(t, ",") end)
local r = try("getCraftRecipe", function() return sm:getCraftRecipe("Base.MakeRope") end)
try("recipe tostring", function() return tostring(r) end)
try("recipe time", function() return r:getTime() end)
local recipe = list:get(0)
for _, args in ipairs({"none", "recipe", "recipe,player", "player,recipe"}) do end
try("new nil", function() return tostring(CraftRecipeData.new()) end)
try("new Manual", function() return tostring(CraftRecipeData.new(StartMode.Manual)) end)
try("new Manual,player", function() return tostring(CraftRecipeData.new(StartMode.Manual, p)) end)
try("Alloc", function() return tostring(CraftRecipeData.Alloc(StartMode.Manual, p, recipe)) end)
try("StartMode", function() return tostring(StartMode.Manual) .. tostring(StartMode.Automatic) end)
try("HandcraftLogic.new()", function() return tostring(HandcraftLogic.new()) end)
try("HandcraftLogic.new(p)", function() return tostring(HandcraftLogic.new(p, nil)) end)
try("CraftUtil", function() local t = {} for k, v in pairs(CraftUtil) do t[#t+1] = k end table.sort(t) return table.concat(t, ",") end)
try("CraftRecipeManager", function() local t = {} for k, v in pairs(CraftRecipeManager) do t[#t+1] = k end table.sort(t) return table.concat(t, ",") end)

