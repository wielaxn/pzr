-- context: world
-- Cleanup measurements, part 2 (2026-11-15): the picture of the world at the start (is the character window on it), the player's place, the overlay sprite of the street bins and
-- mailboxes found by a scan of the loaded squares, and the item menus of drinks that hold water. Follows CL_cleanup.lua, whose results it completes.
local function strip(v) return (string.gsub(tostring(v), "@%x+", "")) end
P.shot("start_world")
local p = getSpecificPlayer(0)
P.emit("player", { x = p:getX(), y = p:getY(), z = p:getZ() })

-- the bins and mailboxes of the loaded squares
local KINDS = { bin = true, postbox = true, mailbox = true, trashcontainer = true }
local found, counts = {}, {}
local cx, cy = math.floor(p:getX()), math.floor(p:getY())
for x = cx - 45, cx + 45 do
	for y = cy - 45, cy + 45 do
		local sq = getCell():getGridSquare(x, y, 0)
		if sq then
			for i = 0, sq:getObjects():size() - 1 do
				local o = sq:getObjects():get(i)
				for n = 0, o:getContainerCount() - 1 do
					local t = o:getContainerByIndex(n):getType()
					counts[t] = (counts[t] or 0) + 1
					if KINDS[t] and #found < 12 then found[#found + 1] = { t, x, y, o, o:getContainerByIndex(n) } end
				end
			end
		end
	end
end
P.emit("container_types", { counts = counts })

local function spriteName(s) if s == nil then return "nil" end local ok, n = pcall(function() return s:getName() end) return ok and tostring(n) or strip(s) end
local function overlayRow(o, box, label)
	local row = { label = label, items = box:getItems():size() }
	row.sprite = spriteName(o:getSprite())
	local okO, over = pcall(function() return o:getOverlaySprite() end)
	row.overlay = okO and spriteName(over) or ("error " .. tostring(over))
	local okS, attached = pcall(function() return o:getAttachedAnimSprite() end)
	row.attached = okS and (attached and attached:size() or 0) or "error"
	return row
end
local done = {}
for _, f in ipairs(found) do
	local kind, x, y, o, box = f[1], f[2], f[3], f[4], f[5]
	if (done[kind] or 0) < 2 then
		done[kind] = (done[kind] or 0) + 1
		local rows = { overlayRow(o, box, "as_found") }
		local function update()
			local upd = ItemPickerJava and ItemPickerJava.updateOverlaySprite
			if not upd then return "no ItemPickerJava" end
			local ok, err = pcall(function() upd(o) end)
			return ok and "ok" or tostring(err)
		end
		rows[#rows + 1] = overlayRow(o, box, "after_update_" .. update())
		box:removeAllItems()
		rows[#rows + 1] = overlayRow(o, box, "emptied_then_update_" .. update())
		box:AddItem("Base.Apple")
		rows[#rows + 1] = overlayRow(o, box, "one_item_then_update_" .. update())
		for _ = 1, 12 do box:AddItem("Base.Apple") end
		rows[#rows + 1] = overlayRow(o, box, "thirteen_items_then_update_" .. update())
		P.emit("overlay", { kind = kind, at = x .. "," .. y, rows = rows })
	end
end

-- drinks that hold water
local function dump(ctx, depth)
	local rows = {}
	if not ctx or depth > 4 then return rows end
	for i = 1, (ctx.numOptions or 1) - 1 do
		local o = ctx.options[i]
		if o then
			local r = { name = tostring(o.name), grey = o.notAvailable and true or false }
			if o.subOption then
				local ok, sub = pcall(function() return ctx:getSubMenu(o.subOption) end)
				if ok and sub then r.sub = dump(sub, depth + 1) end
			end
			rows[#rows + 1] = r
		end
	end
	return rows
end
local inv = p:getInventory()
local all = getScriptManager():getAllItems()
local tried = 0
for i = 0, all:size() - 1 do
	local full = all:get(i):getFullName()
	if tried < 14 and (string.find(full, "Water") or string.find(full, "Bottle")) and not string.find(full, "Ground") then
		local item = inv:AddItem(full)
		if item then
			tried = tried + 1
			local row = { item = full, water = "?" }
			local okW, w = pcall(function() return item:isWaterSource() end)
			row.isWaterSource = okW and tostring(w) or "error"
			local ok, err = pcall(function() ISInventoryPaneContextMenu.createMenu(0, true, { item }, 100, 100) end)
			row.ok = ok
			if not ok then row.err = tostring(err) end
			row.rows = dump(getPlayerContextMenu(0), 0)
			pcall(function() getPlayerContextMenu(0):hideAndChildren() end)
			inv:Remove(item)
			P.emit("drink_menu", row)
			P.wait(2)
		end
	end
end
P.emit("end", {})
