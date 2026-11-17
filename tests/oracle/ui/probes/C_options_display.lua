-- context: menu
-- Spec: spec/ui/options.md O10, O11; docs/parity/options-audit.md. The display controls of the options screen one at a time, each on its own: the frame rate lock, the vertical
-- sync, the pause on focus loss, the display mode and the resolution. Each is changed with the pointer, APPLY is pressed, the dialog it raises is noted and answered
-- (Yes, else Ok), and the state of the core is written. The stock may reset the Lua after an apply (the probe mod runs the script again from its top): a file in the
-- cache's Lua folder keeps which step was started and which ended, so a step that was not finished when the Lua went is written as `reset = true`.
local PROGRESS = "opt_display_progress.txt"
local TAB_X, TAB_Y = 297, 115
local APPLY = { 712, 633 }

local function click(x, y)
	P.mouse(x, y + 1); P.wait(3)
	P.click(1); P.wait(3)
end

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

local function state()
	local core = getCore()
	local s = {}
	local function get(k, f) local ok, v = pcall(f) s[k] = ok and tostring(v) or "?" end
	get("vsync", function() return core:getOptionVSync() end)
	get("focusloss", function() return core:getOptionPauseOnFocusloss() end)
	get("fullScreen", function() return core:isFullScreen() end)
	get("borderless", function() return core:getOptionBorderlessWindow() end)
	get("screen", function() return core:getScreenWidth() .. "x" .. core:getScreenHeight() end)
	get("frameRate", function() return getPerformance():getFramerate() end)
	get("uncapped", function() return getPerformance():isFramerateUncapped() end)
	return s
end

local function answerDialogs(baseRoot)
	local told = {}
	for _ = 1, 3 do
		local ui = UIManager.getUI()
		if ui:size() <= baseRoot then break end
		local dlg = ui:get(ui:size() - 1):getTable()
		if not dlg then break end
		local buttons = {}
		if type(dlg.children) == "table" then
			for _, c in pairs(dlg.children) do if type(c) == "table" and c.isButton then buttons[#buttons + 1] = c end end
		end
		table.sort(buttons, function(x, y) return x:getAbsoluteX() < y:getAbsoluteX() end)
		local titles, pick = {}, nil
		for _, c in ipairs(buttons) do
			titles[#titles + 1] = tostring(c.title)
			if c.title == "Yes" or ((c.title == "Ok" or c.title == "OK") and not pick) then pick = c end
		end
		pick = pick or buttons[1]
		told[#told + 1] = tostring(dlg.text) .. " [" .. table.concat(titles, "|") .. "]"
		if not pick then break end
		click(pick:getAbsoluteX() + pick.width / 2, pick:getAbsoluteY() + pick.height / 2)
		P.wait(5)
	end
	return told
end

local function control(name)
	for _, o in ipairs(MainOptions.instance.gameOptions.options) do if o.name == name then return o.control end end
end

local function choose(combo, row)
	local cx, cy = combo:getAbsoluteX() + combo.width / 2, combo:getAbsoluteY() + combo.height / 2
	click(cx, cy); P.wait(3)
	local popup = combo.popup
	if not popup then return false end
	local h = popup.itemheight or 24
	click(popup:getAbsoluteX() + 20, popup:getAbsoluteY() + (row - 1) * h + h / 2)
	P.wait(3)
	return true
end

local function tick(c)
	click(c:getAbsoluteX() + (c.boxSize or 22) / 2, c:getAbsoluteY() + (c.itemHgt or 22) / 2)
end

local steps = {
	{ "framerate", function(c) return choose(c, 2) end },
	{ "vsync", function(c) tick(c) end },
	{ "focusloss", function(c) tick(c) end },
	{ "displayMode_borderless", function() return choose(control("displayMode"), 2) end },
	{ "displayMode_fullscreen", function() return choose(control("displayMode"), 1) end },
	{ "displayMode_windowed", function() return choose(control("displayMode"), 3) end },
	{ "resolution_first", function() return choose(control("resolution"), 1) end },
	{ "resolution_second", function() return choose(control("resolution"), 3) end },
}
local controlOf = { framerate = "framerate", vsync = "vsync", focusloss = "focusloss" }

P.wait(180)
local started, done = readProgress()
click(160, 523)
P.wait(40)
local baseRoot = UIManager.getUI():size()
P.emit("start", { started = started, done = done, state = state() })
for _, step in ipairs(steps) do
	local name, action = step[1], step[2]
	if started[name] and not done[name] then
		P.emit("step", { name = name, reset = true, state = state() })
		note(name, "done")
		done[name] = true
	elseif not done[name] then
		local row = { name = name }
		note(name, "started")
		local ctl = controlOf[name] and control(controlOf[name])
		row.before = state()
		local view = MainOptions.instance.tabs.viewList[1].view
		if ctl and view.setYScroll then view:setYScroll(-math.max(0, ctl.y - 100)); P.wait(15) end
		row.how = tostring(action(ctl) or "done")
		P.wait(3)
		click(APPLY[1], APPLY[2])
		P.wait(10)
		row.dialogs = answerDialogs(baseRoot)
		P.wait(60)
		row.after = state()
		row.rootSize = UIManager.getUI():size()
		P.emit("step", row)
		note(name, "done")
		done[name] = true
	end
end
P.emit("finished", { state = state() })
