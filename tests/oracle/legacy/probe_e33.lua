-- E33 probe: the kinds with no stock block, names starting with Zz.
local emit = ...
for _, k in ipairs({ "string_list", "item_filter", "fluid_filter", "legacy_recipe", "unique_recipe" }) do
    PzrScriptsDump.marked(k, { "Zz" }, emit)
end
local sm = getScriptManager()
emit("stock counts: recipes=" .. tostring(sm:getAllRecipes():size()) .. " unique=" .. tostring(sm:getAllUniqueRecipes():size())
    .. " filters=" .. tostring(sm:getAllItemFilters():size()) .. " fluidFilters=" .. tostring(sm:getAllFluidFilters():size())
    .. " stringLists=" .. tostring(sm:getAllStringLists():size()))
emit("done")
