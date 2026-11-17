-- context: menu
-- Spec: spec/ui/options.md; docs/parity/options-audit.md. For every option object of the options screen (118 of them), changes its control with the pointer the way a
-- player does (a tick box is clicked, a choice box opened and a row clicked, a slider or volume bar clicked), presses APPLY, and writes one row with the screen's name
-- of the option, its tab, the class and the list of choices of its control, and every option of the core that changed value, as `name: old -> new`.
-- The display mode and the resolution are left out (they open a confirmation); `PZR_ONLY` in `getCore()` is not used. Runs on the stock client and on ours.
local TAB_X = { 297, 461, 574, 671, 787, 903, 1015 }
local TAB_Y = 115
local APPLY = { 712, 633 }

local function click(x, y)
	P.mouse(x, y + 1); P.wait(3)
	P.click(1); P.wait(3)
end

local function plain(v)
	local t = type(v)
	if t == "number" or t == "boolean" then return v end
	if t == "string" and #v < 100 then return v end
	return nil
end

local function snapshot()
	local core = getCore()
	local s = {}
	for i = 0, core:getOptionCount() - 1 do
		local o = core:getOptionByIndex(i)
		s[o:getName()] = tostring(o:getValueAsString())
	end
	local ok, w = pcall(function() return core:getScreenWidth() end)
	s["#screenWidth"] = ok and tostring(w) or "?"
	ok, w = pcall(function() return core:getScreenHeight() end)
	s["#screenHeight"] = ok and tostring(w) or "?"
	ok, w = pcall(function() return core:isFullScreen() end)
	s["#fullScreen"] = ok and tostring(w) or "?"
	ok, w = pcall(function() return getPerformance():getFramerate() end)
	s["#frameRate"] = ok and tostring(w) or "?"
	ok, w = pcall(function() return getPerformance():isFramerateUncapped() end)
	s["#uncapped"] = ok and tostring(w) or "?"
	for _, name in ipairs({ "getFogQuality", "getViewConeOpacity", "getPuddlesQuality", "getWaterQuality", "getLightingFPS", "getUIRenderFPS" }) do
		ok, w = pcall(function() return getPerformance()[name](getPerformance()) end)
		s["#perf." .. name] = ok and tostring(w) or "?"
	end
	ok, w = pcall(function() return getSoundManager():getSoundVolume() end)
	s["#soundManagerSound"] = ok and tostring(w) or "?"
	ok, w = pcall(function() return getSoundManager():getMusicVolume() end)
	s["#soundManagerMusic"] = ok and tostring(w) or "?"
	return s
end

local function diff(a, b)
	local out = {}
	for k, v in pairs(b) do
		if a[k] ~= v then out[#out + 1] = k .. ": " .. tostring(a[k]) .. " -> " .. v end
	end
	table.sort(out)
	return out
end

local function contains(root, target, depth)
	if root == target then return true end
	if depth > 12 or type(root.children) ~= "table" then return false end
	for _, c in pairs(root.children) do
		if type(c) == "table" and contains(c, target, depth + 1) then return true end
	end
	return false
end

local function choices(control)
	local out = {}
	local o = control.options
	if type(o) ~= "table" then return out end
	for i = 1, #o do
		local item = o[i]
		if type(item) == "table" then out[#out + 1] = plain(item.text) or plain(item.name) or "?" else out[#out + 1] = plain(item) end
	end
	return out
end

local function tabOf(control)
	local list = MainOptions.instance.tabs.viewList
	for i, v in ipairs(list) do
		if v.view and contains(v.view, control, 0) then return i, v.view end
	end
	return nil, nil
end

local function toTab(i)
	click(TAB_X[i], TAB_Y)
	P.wait(8)
end

local function scrollTo(view, control)
	local want = math.max(0, control.y - 100)
	if view.setYScroll then view:setYScroll(-want) end
	P.wait(15)
end

local function centre(control)
	return control:getAbsoluteX() + control.width / 2, control:getAbsoluteY() + control.height / 2
end

local function changeTick(control)
	local boxSize = control.boxSize or 22
	local x = control:getAbsoluteX() + boxSize / 2
	local y = control:getAbsoluteY() + (control.itemHgt or 22) / 2
	click(x, y)
	return "tick"
end

local function changeCombo(control)
	local cx, cy = centre(control)
	click(cx, cy)
	P.wait(3)
	local popup = control.popup
	if not popup then return "no popup" end
	local current = control.selected or 1
	local row = (current == 1) and 2 or 1
	if (control.options and #control.options < 2) then click(cx, cy) return "one choice" end
	local itemH = popup.itemheight or 24
	local py = popup:getAbsoluteY()
	local px = popup:getAbsoluteX()
	click(px + 20, py + (row - 1) * itemH + itemH / 2)
	P.wait(3)
	return "combo row " .. row
end

local function changeSlider(control)
	local before = control.currentValue
	local x0, w = control:getAbsoluteX(), control.width
	local y = control:getAbsoluteY() + control.height / 2
	click(x0 + w * 0.25, y)
	if control.currentValue == before then click(x0 + w * 0.75, y) end
	return "slider"
end

local function kindOf(control)
	if control.isCombobox then return "combo" end
	if control.isTickBox then return "tick" end
	if control.isSlider then return "slider" end
	if control.isSliderPanel then return "sliderpanel" end
	if control.isButton then return "button" end
	return "other"
end

local function controlState(control)
	if control.isTickBox then
		local out = {}
		for i = 1, #(control.options or {}) do out[#out + 1] = control.selected[i] end
		return out
	end
	if control.isCombobox then return control.selected end
	return control.currentValue
end

-- A dialog the APPLY button raised ("Keep these screen settings?" or "Restart Project Zomboid to apply changes."): its text and buttons are noted, and the
-- button that accepts it (Yes, else OK, else the first one) is clicked. Returns the texts of the dialogs answered.
local function answerDialogs(baseRoot)
	local told = {}
	for _ = 1, 3 do
		local ui = UIManager.getUI()
		if ui:size() <= baseRoot then break end
		local dlg = ui:get(ui:size() - 1):getTable()
		if not dlg then break end
		local buttons = {}
		if type(dlg.children) == "table" then
			for _, c in pairs(dlg.children) do
				if type(c) == "table" and c.isButton then buttons[#buttons + 1] = c end
			end
		end
		table.sort(buttons, function(x, y) return x:getAbsoluteX() < y:getAbsoluteX() end)
		local titles = {}
		local pick
		for _, c in ipairs(buttons) do
			titles[#titles + 1] = tostring(c.title)
			if c.title == "Yes" or (c.title == "Ok" and not pick) or (c.title == "OK" and not pick) then pick = c end
		end
		pick = pick or buttons[1]
		told[#told + 1] = tostring(dlg.text) .. " [" .. table.concat(titles, "|") .. "]"
		if not pick then break end
		click(pick:getAbsoluteX() + pick.width / 2, pick:getAbsoluteY() + pick.height / 2)
		P.wait(5)
	end
	return told
end

-- The stock may reset the Lua after an apply and the probe mod then runs the script again from its top: a file in the cache's Lua folder keeps which option was started
-- and which ended, so the run goes on after the option that was last started, which is written as `reset = true`.
local PROGRESS = "opt_effects_progress.txt"
local function readProgress()
	local started, done = {}, {}
	local ok, reader = pcall(getFileReader, PROGRESS, false)
	if ok and reader then
		local line = reader:readLine()
		while line do
			local name, what = string.match(line, "^(%S+) (%S+)$")
			if name then if what == "started" then started[name] = true else done[name] = true end end
			line = reader:readLine()
		end
		reader:close()
	end
	return started, done
end
local function note(name, what)
	local ok, writer = pcall(getFileWriter, PROGRESS, true, true)
	if ok and writer then writer:write(name .. " " .. what .. "\r\n") writer:close() end
end

local SKIP = { displayMode = true, resolution = true }

local startedBefore, doneBefore = readProgress()
local resumed = false
for _ in pairs(startedBefore) do resumed = true end
P.wait(resumed and 900 or 180)
click(160, 523)
P.wait(40)
local options = MainOptions.instance.gameOptions.options
local baseRoot = UIManager.getUI():size()
P.emit("opt_count", { n = #options })
for index, opt in ipairs(options) do
	local control = opt.control
	local row = { index = index, name = opt.name, id = control and control.ID or nil }
	if doneBefore[opt.name] then
		row = nil
	elseif startedBefore[opt.name] then
		row.reset = true
		note(opt.name, "done")
	elseif SKIP[opt.name] or not control then
		row.skipped = SKIP[opt.name] and "left out" or "no control"
	else
		local tab, view = tabOf(control)
		row.tab = tab
		row.kind = kindOf(control)
		row.choices = choices(control)
		if not tab then
			row.skipped = "not in a tab"
		elseif row.kind == "button" or row.kind == "other" then
			row.skipped = "not a value control"
		else
			note(opt.name, "started")
			toTab(tab)
			scrollTo(view, control)
			local before = snapshot()
			row.controlBefore = controlState(control)
			local how
			if row.kind == "tick" then how = changeTick(control)
			elseif row.kind == "combo" then how = changeCombo(control)
			else how = changeSlider(control) end
			row.how = how
			row.abs = { control:getAbsoluteX(), control:getAbsoluteY(), control.width, control.height, view:getYScroll(), control.y }
			P.wait(3)
			row.controlAfter = controlState(control)
			row.changedFlag = MainOptions.instance.gameOptions.changed
			click(APPLY[1], APPLY[2])
			P.wait(6)
			row.changed = diff(before, snapshot())
			row.rootSize = UIManager.getUI():size()
			if row.rootSize > baseRoot then
				row.dialog = answerDialogs(baseRoot)
				P.wait(5)
				row.changedAfterDialog = diff(before, snapshot())
				row.rootAfterDismiss = UIManager.getUI():size()
			end
		end
	end
	if row then
		if not row.reset then note(opt.name, "done") end
		P.emit("opt", row)
	end
end
