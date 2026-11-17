-- context: world
-- Cleanup measurements, part 7 (2026-11-15): which interface elements take the wheel, by the zoom after two notches up with the pointer over each. Cases: the bare view, the
-- character window, the inventory page and the loot page collapsed (headers) and pinned open, the hotbar, the equipped-item column, the clock, a context menu, the
-- Escape menu. Rows `wheel7`: the zoom before and after, the wheel events seen, and the element under the pointer.
local core = getCore()
local function settle()
	local n0 = P.frame()
	while P.frame() - n0 < 600 and core:getZoom(0) ~= core:getNextZoom(0, 0) do P.wait(1) end
	P.wait(20)
end
local events = {}
Events.OnMouseWheel.Add(function(w) events[#events + 1] = w end)
local function under(x, y)
	local ui, found = UIManager.getUI(), nil
	for i = 0, ui:size() - 1 do
		local e = ui:get(i)
		if e:isVisible() and x >= e:getX() and x < e:getX() + e:getWidth() and y >= e:getY() and y < e:getY() + e:getHeight() then
			local t = e:getTable()
			found = tostring(t and t.Type)
		end
	end
	return found
end
local function wheelAt(tag, x, y)
	P.mouse(x, y) P.wait(5)
	local before = core:getZoom(0)
	events = {}
	local over = under(x, y)
	for _ = 1, 2 do P.wheel(1) P.wait(10) end
	P.wait(60)
	settle()
	local after = core:getZoom(0)
	P.emit("wheel7", { tag = tag, x = x, y = y, zoom_before = before, zoom_after = after, events = events, top_element = over })
	for _ = 1, 2 do P.wheel(-1) P.wait(10) end
	P.wait(60)
	settle()
end
P.wait(30)
wheelAt("bare_view", 900, 500)
wheelAt("character_window", 450, 300)
wheelAt("inventory_header_collapsed", 400, 8)
wheelAt("loot_header_collapsed", 850, 8)
wheelAt("hotbar", 640, 680)
wheelAt("equipped_column", 30, 300)
wheelAt("clock", 1200, 20)
-- the character window closed, the inventory and the loot pages pinned open by their pin buttons
local ui = UIManager.getUI()
for i = 0, ui:size() - 1 do
	local t = ui:get(i):getTable()
	if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
end
P.wait(5)
P.mouse(631, 8) P.wait(5) P.click(1) P.wait(20)
P.mouse(1058, 8) P.wait(5) P.click(1) P.wait(20)
P.mouse(900, 500) P.wait(5)
local opened = {}
for i = 0, ui:size() - 1 do
	local e = ui:get(i)
	local t = e:getTable()
	if t and t.Type == "ISInventoryPage" then opened[#opened + 1] = e:getX() .. "," .. e:getY() .. "," .. e:getWidth() .. "," .. e:getHeight() end
end
P.emit("pages", { rows = opened })
wheelAt("inventory_pane_open", 400, 150)
wheelAt("loot_pane_open", 850, 150)
-- a context menu under the pointer
local item = getSpecificPlayer(0):getInventory():AddItem("Base.Apple")
ISInventoryPaneContextMenu.createMenu(0, true, { item }, 700, 400)
P.wait(10)
wheelAt("context_menu", 740, 430)
getPlayerContextMenu(0):hideAndChildren()
P.wait(10)
P.key("Escape") P.wait(30)
wheelAt("escape_menu_centre", 640, 360)
wheelAt("escape_menu_corner", 1100, 600)
P.key("Escape") P.wait(30)
P.emit("end", {})
