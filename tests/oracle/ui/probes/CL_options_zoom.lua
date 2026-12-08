-- context: world
-- BUG-FRAMERATE-ZOOM (2026-11-22): in the played game, opens the Escape menu and its Options screen with the pointer, changes the control of each option named in the global
-- PZR_OPTIONS_TO_TRY (a list of option names of the screens; PZR_OPTION_ROWS names the row of a choice list to click, the second by default) the way a player does (a tick box clicked, a choice list opened and its second row clicked), presses APPLY, answers the
-- dialogs the screen raises, leaves the screens and writes one row `option` per name: the options the camera reads before and after (`zoom`, `zoomLevels2x`, `autozoom`), the
-- frame rate, the window size and the dialogs answered. Public Lua API only. Runs on the stock client and on ours.
local TAB_X = { 297, 461, 574, 671, 787, 903, 1015 }
local TAB_Y = 115
local APPLY = { 712, 633 }
local OPTIONS_ENTRY = { 185, 448 }

local function click(x, y)
	P.mouse(x, y + 1); P.wait(3)
	P.mousedown(1); P.wait(3)
	P.mouseup(1); P.wait(3)
end

local function core_values()
	local core, values = getCore(), {}
	for i = 0, core:getOptionCount() - 1 do
		local o = core:getOptionByIndex(i)
		values[o:getName()] = tostring(o:getValueAsString())
	end
	return {
		zoom = values.zoom, zoomLevels2x = values.zoomLevels2x, autozoom = values.autozoom, frameRate = values.frameRate, vsync = values.vsync,
		framerate_cap = getPerformance():getFramerate(), uncapped = getPerformance():isFramerateUncapped(),
		width = core:getScreenWidth(), height = core:getScreenHeight(), full_screen = core:isFullScreen(),
	}
end

local function holds(root, target, depth)
	if root == target then return true end
	if depth > 12 or type(root.children) ~= "table" then return false end
	for _, child in pairs(root.children) do
		if type(child) == "table" and holds(child, target, depth + 1) then return true end
	end
	return false
end

local function option_named(name)
	for _, option in ipairs(MainOptions.instance.gameOptions.options) do
		if option.name == name then return option.control end
	end
end

local function tab_of(control)
	for index, tab in ipairs(MainOptions.instance.tabs.viewList) do
		if tab.view and holds(tab.view, control, 0) then return index, tab.view end
	end
end

local function choices_of(control)
	local out = {}
	for i = 1, #(control.options or {}) do
		local item = control.options[i]
		out[#out + 1] = type(item) == "table" and tostring(item.text or item.name) or tostring(item)
	end
	return out
end

local function change(control, wanted_row)
	local x, y = control:getAbsoluteX(), control:getAbsoluteY()
	if control.isTickBox then
		click(x + (control.boxSize or 22) / 2, y + (control.itemHgt or 22) / 2)
		return "tick"
	end
	click(x + control.width / 2, y + control.height / 2)
	local popup = control.popup
	if not popup then return "no popup" end
	local height = popup.itemheight or 24
	local row = wanted_row or 2
	click(popup:getAbsoluteX() + 20, popup:getAbsoluteY() + (row - 1) * height + height / 2)
	return "combo row " .. row
end

-- the dialogs the screen raised ("Keep these screen settings?", "Restart ..."): the button that accepts is clicked
local function answer_dialogs(root_size)
	local told = {}
	for _ = 1, 3 do
		local ui = UIManager.getUI()
		if ui:size() <= root_size then break end
		local dialog = ui:get(ui:size() - 1):getTable()
		if not dialog or type(dialog.children) ~= "table" then break end
		local pick
		for _, child in pairs(dialog.children) do
			if type(child) == "table" and child.isButton and (child.title == "Yes" or child.title == "Ok" or child.title == "OK") then pick = child end
		end
		if not pick then break end
		told[#told + 1] = tostring(dialog.text)
		click(pick:getAbsoluteX() + pick.width / 2, pick:getAbsoluteY() + pick.height / 2)
		P.wait(5)
	end
	return told
end

P.wait(30)
for _, name in ipairs(PZR_OPTIONS_TO_TRY) do
	local row = { name = name, before = core_values() }
	P.key("Escape"); P.wait(30)
	click(OPTIONS_ENTRY[1], OPTIONS_ENTRY[2]); P.wait(40)
	local control = MainOptions.instance and option_named(name)
	if not control then
		row.error = "no such option on the screens"
	else
		local tab, view = tab_of(control)
		click(TAB_X[tab], TAB_Y); P.wait(8)
		if view.setYScroll then view:setYScroll(-math.max(0, control.y - 100)) end
		P.wait(15)
		local roots = UIManager.getUI():size()
		row.choices = choices_of(control)
		row.selected_before = control.selected
		row.how = change(control, (PZR_OPTION_ROWS or {})[name])
		row.selected_after = control.selected
		P.wait(3)
		click(APPLY[1], APPLY[2]); P.wait(6)
		row.dialogs = answer_dialogs(roots)
		P.wait(10)
		row.after_apply = core_values()
		MainOptions.instance:onOptionMouseDown({ internal = "BACK" }) -- the screen's Back button
		P.wait(10)
	end
	P.key("Escape"); P.wait(30)
	row.after = core_values()
	P.emit("option", row)
end
