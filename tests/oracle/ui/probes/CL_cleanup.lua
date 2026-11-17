-- context: world
-- Cleanup measurements (2026-11-15), one run: (1) the interface elements of the world at the start and which are shown (the character window), (2) the played
-- character's current state and fishing answer, (3) the answers of the names the item menus ask (arguments and results of the first calls) together with the
-- rows of the item menus of a food, a weapon, a bag, a drink, a tool and a tin, (4) the overlay sprite of street bins and mailboxes before and after the picker's
-- overlay update, (5) the zoom after wheel notches with no menu, with the Escape menu open and with the inventory page open.
-- The probe is run the same way on our engine (the test game_start.rs), where P is a small shim (emit, wait, key, wheel, mouse).
local function strip(v) return (string.gsub(tostring(v), "@%x+", "")) end
local function show(v)
	local t = type(v)
	if t == "string" or t == "number" or t == "boolean" or t == "nil" then return tostring(v) end
	return strip(v)
end

-- (1) the interface at the start
local function listUi()
	local ui, rows = UIManager.getUI(), {}
	for i = 0, ui:size() - 1 do
		local e = ui:get(i)
		local t = e:getTable()
		rows[#rows + 1] = tostring(t and t.Type) .. " vis=" .. tostring(e:isVisible()) .. " " .. e:getX() .. "," .. e:getY() .. "," .. e:getWidth() .. "," .. e:getHeight()
	end
	return rows
end
P.emit("start_ui", { rows = listUi() })

-- (2) the character's state
local p = getSpecificPlayer(0)
local function state()
	local s = p:getCurrentState()
	local row = { value = show(s), kind = type(s) }
	local okF, fishing = pcall(function() return p:isFishing() end)
	row.isFishing_ok = okF
	row.isFishing = show(fishing)
	local okE, equal = pcall(function() return p:getCurrentState() == FishingState.instance() end)
	row.equals_fishing_state = okE and tostring(equal) or ("error " .. tostring(equal))
	local okS, same = pcall(function() return p:getCurrentState() == p:getCurrentState() end)
	row.equals_itself = okS and tostring(same) or "error"
	local okI, idle = pcall(function() return p:getCurrentState() == IdleState.instance() end)
	row.equals_idle_state = okI and tostring(idle) or "error"
	return row
end
P.emit("state_idle", state())

-- (3) wrapped names
local WANT = {
	getWorldStaticItem = true, getAnimalTracks = true, getMediaData = true, hasComponent = true, isTwoHandWeapon = true, isWaterSource = true,
	getUsedInRecipes = true, hasResearchableRecipes = true, isItemType = true, isUsedInBuildRecipes = true, getUniqueRecipeItems = true, isAdmin = true,
	setDisplayCursor = true, isDisplayCursor = true, setDrag = true, getNearVehicle = true, getUseableVehicle = true, getOverlaySprite = true,
	updateOverlaySprite = true,
}
local LOG, SEEN, PER = {}, {}, {}
local PER_NAME, TOTAL = 4, 400
local function wrapped(orig, label)
	return function(...)
		local a, b = orig(...)
		if #LOG < TOTAL and (PER[label] or 0) < PER_NAME then
			local first = (select(1, ...))
			local self = (type(first) == "userdata" or type(first) == "table") and strip(first) or tostring(first)
			local args = {}
			for i = 2, select("#", ...) do args[#args + 1] = show((select(i, ...))) end
			local line = label .. " self=" .. self .. " args=(" .. table.concat(args, ", ") .. ") -> " .. show(a) .. (b ~= nil and (", " .. show(b)) or "")
			if not SEEN[line] then SEEN[line] = true PER[label] = (PER[label] or 0) + 1 LOG[#LOG + 1] = line end
		end
		return a, b
	end
end
local function wrapIndex(idx, prefix)
	local keys = {}
	for k, v in pairs(idx) do if type(v) == "function" and WANT[k] then keys[#keys + 1] = k end end
	for _, k in ipairs(keys) do idx[k] = wrapped(idx[k], prefix .. "." .. tostring(k)) end
end
for cls, mt in pairs(__classmetatables) do
	local idx = rawget(mt, "__index")
	if type(idx) == "table" then wrapIndex(idx, (string.gsub(string.gsub(tostring(cls), "^class ", ""), "^.*%.", ""))) end
end
for name, v in pairs(_G) do
	if type(v) == "table" and rawget(v, "class") ~= nil then wrapIndex(v, "S:" .. tostring(name)) end
end
if WANT.isAdmin and type(isAdmin) == "function" then local o = isAdmin isAdmin = wrapped(o, "G:isAdmin") end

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

local inv = p:getInventory()
local ITEMS = { "Base.Apple", "Base.Axe", "Base.Bag_Schoolbag", "Base.WaterBottleFull", "Base.Hammer", "Base.TinnedBeans", "Base.Pop", "Base.Book", "Base.Pistol", "Base.Nails" }
for _, full in ipairs(ITEMS) do
	local item = inv:AddItem(full)
	local row = { item = full }
	if item then
		local ok, err = pcall(function() ISInventoryPaneContextMenu.createMenu(0, true, { item }, 100, 100) end)
		row.ok = ok
		if not ok then row.err = tostring(err) end
		local menu = getPlayerContextMenu(0)
		row.rows = dump(menu, 0)
		pcall(function() menu:hideAndChildren() end)
		inv:Remove(item)
	else
		row.ok = false
		row.err = "no item"
	end
	P.emit("item_menu", row)
	P.wait(2)
end
-- a stack of three apples, the list the page hands over for a stack
local apples = { inv:AddItem("Base.Apple"), inv:AddItem("Base.Apple"), inv:AddItem("Base.Apple") }
local okStack, errStack = pcall(function() ISInventoryPaneContextMenu.createMenu(0, true, apples, 100, 100) end)
P.emit("item_menu", { item = "Base.Apple x3", ok = okStack, err = (not okStack) and tostring(errStack) or nil, rows = dump(getPlayerContextMenu(0), 0) })
pcall(function() getPlayerContextMenu(0):hideAndChildren() end)
for _, a in ipairs(apples) do inv:Remove(a) end
P.emit("name_calls", { log = LOG })

-- (4) the overlay sprite of bins and mailboxes
local BINS = { { "bin", 10680, 10248 }, { "bin", 10654, 10273 }, { "postbox", 10656, 10228 }, { "postbox", 10657, 10223 } }
local function spriteName(s) if s == nil then return "nil" end local ok, n = pcall(function() return s:getName() end) return ok and tostring(n) or strip(s) end
local function overlayRow(o, box, label)
	local row = { label = label, items = box:getItems():size() }
	row.sprite = spriteName(o:getSprite())
	local okO, over = pcall(function() return o:getOverlaySprite() end)
	row.overlay = okO and spriteName(over) or ("error " .. tostring(over))
	return row
end
for _, b in ipairs(BINS) do
	p:setX(b[2] + 1.5) p:setY(b[3] + 0.5)
	P.wait(120)
	local sq = getCell():getGridSquare(b[2], b[3], 0)
	local found
	if sq then
		for i = 0, sq:getObjects():size() - 1 do
			local o = sq:getObjects():get(i)
			for n = 0, o:getContainerCount() - 1 do
				if o:getContainerByIndex(n):getType() == b[1] then found = { o, o:getContainerByIndex(n) } end
			end
		end
	end
	if not found then
		P.emit("overlay", { kind = b[1], at = b[2] .. "," .. b[3], square = tostring(sq ~= nil), found = false })
	else
		local o, box = found[1], found[2]
		local rows = { overlayRow(o, box, "as_found") }
		local upd = ItemPickerJava and ItemPickerJava.updateOverlaySprite
		local function update() if upd then local ok, err = pcall(function() upd(o) end) return ok and "ok" or tostring(err) end return "no ItemPickerJava" end
		local u1 = update()
		rows[#rows + 1] = overlayRow(o, box, "after_update_" .. u1)
		local saved = {}
		for i = 0, box:getItems():size() - 1 do saved[#saved + 1] = box:getItems():get(i) end
		box:removeAllItems()
		local u2 = update()
		rows[#rows + 1] = overlayRow(o, box, "emptied_then_update_" .. u2)
		box:AddItem("Base.Apple")
		update()
		rows[#rows + 1] = overlayRow(o, box, "one_item_then_update")
		for _ = 1, 12 do box:AddItem("Base.Apple") end
		update()
		rows[#rows + 1] = overlayRow(o, box, "thirteen_items_then_update")
		P.emit("overlay", { kind = b[1], at = b[2] .. "," .. b[3], found = true, rows = rows })
	end
end

-- (5) the wheel
local core = getCore()
local function settle()
	local n0 = P.frame()
	while P.frame() - n0 < 1200 and core:getZoom(0) ~= core:getNextZoom(0, 0) do P.wait(1) end
	P.wait(20)
end
local events = {}
Events.OnMouseWheel.Add(function(w) events[#events + 1] = w end)
local function wheelAt(tag, x, y, dir, notches)
	P.mouse(x, y) P.wait(5)
	local before = core:getZoom(0)
	events = {}
	for _ = 1, notches do P.wheel(dir) P.wait(10) end
	P.wait(60)
	settle()
	local after = core:getZoom(0)
	P.emit("wheel", { tag = tag, x = x, y = y, dir = dir, notches = notches, zoom_before = before, zoom_after = after, events = events, ui = listUi() })
	-- put the zoom back
	for _ = 1, notches do P.wheel(-dir) P.wait(10) end
	P.wait(60)
	settle()
end
P.wait(30)
wheelAt("open_world", 640, 360, 1, 2)
P.key("Escape") P.wait(30)
P.emit("escape_menu", { ui = listUi() })
wheelAt("escape_menu_centre", 640, 360, 1, 2)
wheelAt("escape_menu_corner", 1100, 600, 1, 2)
P.key("Escape") P.wait(30)
P.emit("escape_closed", { ui = listUi() })
-- the inventory page open: the wheel over the page, and over the world beside it
local page = getPlayerInventory(0)
if page then pcall(function() page:setVisible(true) page:addToUIManager() end) end
P.wait(20)
wheelAt("inventory_page_open_over_world", 640, 600, 1, 2)
wheelAt("inventory_page_open_over_page", 300, 120, 1, 2)
P.emit("end", {})
