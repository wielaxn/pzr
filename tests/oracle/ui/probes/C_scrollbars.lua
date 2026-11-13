-- context: menu
-- Rules of the list scrolling of the shipped Lua (ISScrollBar, ISScrollingListBox): the state of every visible scroll bar and its list, as the Lua keeps it,
-- on the spawn selection screen (the list fits: nothing to scroll) and on the occupation list of the character creation (it does not), after the wheel, a drag of
-- the thumb and clicks on the arrow areas; and a picture after each step (window pixels at 1280 by 720). Harness `ui_scroll`.
local function moveTo(x, y)   -- P.mouse is in window pixels: the game's pointer row is the host row minus one (measured, run s4)
	P.mouse(x, y + 1); P.wait(3)
end

-- The numbers, booleans and short texts of a Lua table: what the Lua itself keeps about an element.
local function fields(t)
	local out = {}
	for k, v in pairs(t) do
		local kind = type(v)
		if kind == "number" or kind == "boolean" or (kind == "string" and #v < 40) then out[tostring(k)] = v end
	end
	return out
end

-- Every visible ISScrollBar of the interface, with the fields of its own table and of its parent's table, and its place on the screen.
local function bars()
	local rows = {}
	local function walk(element)
		if not element:isVisible() then return end
		local t = element:getTable()
		if t ~= nil and t.Type == "ISScrollBar" then
			local parent = t.parent
			rows[#rows + 1] = {
				x = element:getAbsoluteX(), y = element:getAbsoluteY(), w = element:getWidth(), h = element:getHeight(),
				bar = fields(t), parent_type = parent and tostring(parent.Type) or "none", parent = parent and fields(parent) or {},
				parent_x = parent and parent.javaObject and parent.javaObject:getAbsoluteX() or -1,
				parent_y = parent and parent.javaObject and parent.javaObject:getAbsoluteY() or -1,
				scroll_y = parent and parent.javaObject and parent.javaObject:getYScroll() or -1,
				scroll_x = parent and parent.javaObject and parent.javaObject:getXScroll() or -1,
				scroll_height = parent and parent.javaObject and parent.javaObject:getScrollHeight() or -1,
			}
		end
		local children = element:getControls()
		for i = 0, (children ~= nil and children:size() or 0) - 1 do walk(children:get(i)) end
	end
	local roots = UIManager.getUI()
	for i = 0, roots:size() - 1 do walk(roots:get(i)) end
	return rows
end
local function look(name)
	P.shot(name); P.wait(2)
	P.emit(name, { bars = bars() })
end

P.wait(180)
local ms = MainScreen.instance
ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
ms.soloScreen:setVisible(true)
ms.soloScreen:onItemClick(ms.soloScreen.panels[1], 0, 0)
ms.soloScreen:clickPlay()
P.wait(60)
look("spawn_list")
-- what the spawn screen's elements keep, for the layout of the screen
do
	local rows = {}
	local function walk(element, depth)
		local t = element:getTable()
		rows[#rows + 1] = { depth = depth, type = t and tostring(t.Type) or "?", visible = element:isVisible(), x = element:getX(), y = element:getY(), w = element:getWidth(), h = element:getHeight(), fields = t and fields(t) or {} }
		local children = element:getControls()
		for i = 0, (children ~= nil and children:size() or 0) - 1 do if depth < 2 then walk(children:get(i), depth + 1) end end
	end
	walk(MapSpawnSelect.instance.javaObject, 0)
	P.emit("spawn_elements", { rows = rows })
end
-- the wheel over a list that fits, and a click on the bar's place
moveTo(640, 150); P.wheel(-1); P.wait(5)
look("spawn_wheel")
-- the occupation screen
MapSpawnSelect.instance:onOptionMouseDown({ internal = "NEXT" })
P.wait(60)
look("occ_start")

-- The list to work on: the occupation screen's list at the top left of the four lists, 49 rows in a box of 253 pixels (the bar of the list whose parent starts at 433, 96).
local function target()
	for _, row in ipairs(bars()) do
		if math.abs(row.parent_x - 433) < 2 and row.parent_y == 96 then return row end
	end
end
local function step(name, action)
	action()
	P.wait(5)
	look(name)
end
local function thumb_centre()
	local row = target()
	return row.x + row.bar.barx + row.bar.barwidth / 2, row.y + row.bar.bary + row.bar.barheight / 2
end

-- the wheel: three notches down over the list, then one up
moveTo(640, 220)
step("wheel_down1", function() P.wheel(-1) end)
step("wheel_down2", function() P.wheel(-1) end)
step("wheel_down3", function() P.wheel(-1) end)
step("wheel_up1", function() P.wheel(1) end)
-- the thumb: press on it, drag 40 pixels down in four moves, let go
local tx, ty = thumb_centre()
moveTo(tx, ty)
step("thumb_press", function() P.mousedown(1) end)
for i = 1, 4 do step("thumb_drag" .. i, function() moveTo(tx, ty + 10 * i) end) end
step("thumb_release", function() P.mouseup(1) end)
-- the arrow areas: the lower one three times, the upper one twice
local row = target()
local bottom = row.y + row.h - 6
for i = 1, 3 do
	moveTo(row.x + row.w / 2, bottom)
	step("arrow_down" .. i, function() P.click(1) end)
end
local top = row.y + 6
for i = 1, 2 do
	moveTo(row.x + row.w / 2, top)
	step("arrow_up" .. i, function() P.click(1) end)
end
-- a click on the track below the thumb, and one above it
moveTo(row.x + row.w / 2, row.y + row.h / 2 + 40)
step("track_below", function() P.click(1) end)
moveTo(row.x + row.w / 2, row.y + 40)
step("track_above", function() P.click(1) end)
