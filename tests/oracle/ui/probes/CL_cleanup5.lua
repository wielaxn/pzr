-- context: world
-- Cleanup measurements, part 5 (2026-11-15): the item menu of drinks and the calls it makes on the fluid classes (arguments and results of the first calls of each
-- name of `FluidContainer`, `Fluid` and `FluidCategory`), with what each container holds. Follows CL_cleanup.lua (the soda can's menu has `Drink` and a `Fluid` submenu).
local function strip(v) return (string.gsub(tostring(v), "@%x+", "")) end
local function show(v)
	local t = type(v)
	if t == "string" or t == "number" or t == "boolean" or t == "nil" then return tostring(v) end
	return strip(v)
end
local LOG, SEEN, PER = {}, {}, {}
local PER_NAME, TOTAL = 3, 300
local function wrapped(orig, label)
	return function(...)
		local a, b = orig(...)
		if #LOG < TOTAL and (PER[label] or 0) < PER_NAME then
			local args = {}
			for i = 2, select("#", ...) do args[#args + 1] = show((select(i, ...))) end
			local line = label .. " args=(" .. table.concat(args, ", ") .. ") -> " .. show(a) .. (b ~= nil and (", " .. show(b)) or "")
			if not SEEN[line] then SEEN[line] = true PER[label] = (PER[label] or 0) + 1 LOG[#LOG + 1] = line end
		end
		return a, b
	end
end
local CLASSES = { FluidContainer = true, Fluid = true, FluidCategory = true, FluidType = true }
for cls, mt in pairs(__classmetatables) do
	local name = (string.gsub(string.gsub(tostring(cls), "^class ", ""), "^.*%.", ""))
	local idx = rawget(mt, "__index")
	if CLASSES[name] and type(idx) == "table" then
		local keys = {}
		for k, v in pairs(idx) do if type(v) == "function" then keys[#keys + 1] = k end end
		for _, k in ipairs(keys) do idx[k] = wrapped(idx[k], name .. "." .. k) end
	end
end
local function dump(ctx, depth)
	local rows = {}
	if not ctx or depth > 4 then return rows end
	for i = 1, (ctx.numOptions or 1) - 1 do
		local o = ctx.options[i]
		if o then
			local r = { name = tostring(o.name), grey = o.notAvailable and true or false }
			local tip = o.toolTip
			if tip then r.tip = tostring(tip.name or "") .. "|" .. tostring(tip.description or "") end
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
for _, full in ipairs({ "Base.Pop", "Base.PopBottle", "Base.BeerBottle", "Base.WaterDish", "Base.BucketWaterDebug", "Base.WaterRationCanEmpty", "Base.Mug", "Base.Pot" }) do
	local item = inv:AddItem(full)
	local row = { item = full }
	if item then
		local fc = item:getFluidContainer()
		if fc then
			row.amount = tostring(fc:getAmount()) row.capacity = tostring(fc:getCapacity())
			local pf = fc:getPrimaryFluid()
			row.primary = pf and show(pf:getFluidTypeString()) or "nil"
		else
			row.fluid_container = "none"
		end
		LOG = {} SEEN = {} PER = {}
		local ok, err = pcall(function() ISInventoryPaneContextMenu.createMenu(0, true, { item }, 100, 100) end)
		row.ok = ok
		if not ok then row.err = tostring(err) end
		row.rows = dump(getPlayerContextMenu(0), 0)
		row.calls = LOG
		pcall(function() getPlayerContextMenu(0):hideAndChildren() end)
		inv:Remove(item)
	else
		row.err = "no item"
	end
	P.emit("drink_menu", row)
	P.wait(2)
end
P.emit("end", {})
