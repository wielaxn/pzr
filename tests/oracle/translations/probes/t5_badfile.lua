-- translations probe 5: one malformed mod file; what loadFiles does and what is loaded after (needs one TrF* mod)
local emit = ...
local function enc(v)
  if v == nil then return "<nil>" end
  v = tostring(v)
  v = v:gsub("\\", "\\\\"):gsub("\n", "\\n"):gsub("\r", "\\r"):gsub("\t", "\\t")
  return v
end
local ok, err = pcall(function() Translator.loadFiles() end)
emit("loadFiles => " .. (ok and "ok" or ("ERR " .. enc(err))))
for _, k in ipairs({"Tooltip_food_Bowl", "IGUI_health_playerHealth", "Farming_MissingItem", "ContextMenu_PutInContainer",
    "SurvivalGuide_WindowTitle", "UI_mainscreen_exit", "UI_ZzOk", "UI_ZzNum", "UI_ZzNull", "UI_ZzBool", "UI_ZzArr", "UI_ZzObj",
    "UI_ZzB", "UI_ZzS", "UI_ZzU", "UI_ZzC", "UI_ZzD", "UI_ZzT", "UI_ZzE", "UI_ZzNum2", "UI_ZzN", "UI_ZzSemi", "UI_ZzEq", "UI_ZzK", "UI_ZzBig",
    "Moodles_Endurance_lvl1", "Sandbox_SavedPresets", "Challenge_YouHaveOneDay_name", "Stash_AnnotedMap", "EC_Energy",
    "Fluid_Amount", "Credits_x", "credits_start", "AEBS_Intro"}) do
  emit("T " .. k .. " => " .. enc(getTextOrNull(k)))
end
emit("item Base.Axe => " .. enc(getItemNameFromFullType("Base.Axe")))
emit("recipe => " .. enc(getRecipeDisplayName("Make Metal Walls")))
emit("done")
