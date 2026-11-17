-- context: world
-- Gate check (2026-11-16): whether the item menu opens in the stock for the items our sweep still fails on (test water mug, two make-up items, the animal item),
-- what each one answers to the fluid-container question and its menu rows.
local function dump(ctx, depth)
	local rows = {}
	if not ctx or depth > 3 then return rows end
	for i = 1, (ctx.numOptions or 1) - 1 do
		local o = ctx.options[i]
		if o then
			local r = { name = tostring(o.name) }
			if o.subOption then
				local ok, sub = pcall(function() return ctx:getSubMenu(o.subOption) end)
				if ok and sub then r.sub = dump(sub, depth + 1) end
			end
			rows[#rows + 1] = r
		end
	end
	return rows
end
local p = getSpecificPlayer(0)
local inv = p:getInventory()
for _, full in ipairs({ "Base.TestWaterMug", "Base.Lipstick", "Base.MakeupEyeshadow", "Base.Animal", "Base.Mug" }) do
	local row = { item = full }
	local ok0, item = pcall(function() return instanceItem(full) end)
	if ok0 and item then
		inv:AddItem(item)
		local okf, fc = pcall(function() return item:getFluidContainer() end)
		row.fluid_container = okf and tostring(fc ~= nil) or ("error " .. tostring(fc))
		row.is_water_source = tostring(pcall(function() return item:isWaterSource() end) and item:isWaterSource())
		local ok, err = pcall(function() ISInventoryPaneContextMenu.createMenu(0, true, { item }, 100, 100) end)
		row.ok = ok
		if not ok then row.err = tostring(err) end
		row.rows = dump(getPlayerContextMenu(0), 0)
		pcall(function() getPlayerContextMenu(0):hideAndChildren() end)
		pcall(function() inv:Remove(item) end)
	else
		row.err = "no item: " .. tostring(item)
	end
	P.emit("menu_open", row)
	P.wait(2)
end
P.emit("end", {})
