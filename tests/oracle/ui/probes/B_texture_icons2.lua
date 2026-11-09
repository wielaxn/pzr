-- context: menu
-- Item icon lookup for item types found from the script manager rather than guessed names; palette randomness. Spec: textures X18.
local ok0, items = pcall(function() return getScriptManager():getAllItems() end)
if not ok0 then P.emit("no_items", {err = tostring(items)}) return end
local picked, seen = {}, {}
P.emit("item_count", {n = items:size()})
for i = 0, items:size() - 1 do
	local it = items:get(i)
		local ok, cat = pcall(function() return tostring(it:getItemType()) end)
	local ok2, full = pcall(function() return it:getFullName() end)
	if ok and ok2 and cat and not seen[cat] and #picked < 40 then
		seen[cat] = true
		picked[#picked + 1] = full
	end
end
for _, ft in ipairs(picked) do
	local ok, t = pcall(getItemTex, ft)
	local ok2, nm = pcall(getItemTextureName, ft)
	P.emit("icon_type", {type = ft, found = ok and t ~= nil, name = ok2 and tostring(nm) or "ERR", w = (ok and t) and t:getWidth() or -1})
end
local many = {}
for i = 0, items:size() - 1 do
	local it = items:get(i)
	local ok, pal = pcall(function() return it:getPaletteChoices() end)
	if ok and pal and pal:size() > 1 and #many < 5 then many[#many + 1] = it:getFullName() end
end
for _, ft in ipairs(many) do
	local counts, order = {}, {}
	for i = 1, 40 do
		local ok, nm = pcall(getItemTextureName, ft)
		nm = ok and tostring(nm) or "ERR"
		if not counts[nm] then counts[nm] = 0 order[#order + 1] = nm end
		counts[nm] = counts[nm] + 1
	end
	local c = {}
	for i, nm in ipairs(order) do c[i] = counts[nm] end
	P.emit("palette_repeat", {type = ft, names = order, counts = c})
end
