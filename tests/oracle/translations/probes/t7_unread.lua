-- translations probe 7: stock files that no lookup reaches
local emit = ...
local function try(label, f) local ok, r = pcall(f); emit(label .. " => " .. (ok and ("[" .. tostring(r) .. "]") or ("ERR " .. tostring(r)))) end
try("MultiStageBuild key", function() return getTextOrNull("MultiStageBuild_CreateWoodenWall_1") end)
try("UI map key", function() return getTextOrNull("map") end)
try("Items.json absent: getItemText", function() return getItemText("Hammer") end)
try("recipe group", function() return Translator.getRecipeGroupName("RecipeGroup_OpenBox") end)
try("recipe group missing", function() return Translator.getRecipeGroupName("RecipeGroup_Nope") end)
try("evolved stock", function() return Translator.getItemEvolvedRecipeName("Base.Bacon") end)
try("map label stock", function() return Translator.getMapLabelText("MapLabel_Ekron") end)
try("getTextMediaEN RM", function() local k = nil; return "skip" end)
emit("done")
