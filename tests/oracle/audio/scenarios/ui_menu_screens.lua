-- context: menu
-- Audio trace scenario `ui_menu_screens` (tools/audio/trace_stock.py): the main menu beyond one click. A quick sweep of the pointer over the menu entries (the
-- earlier highlight is still playing), the credits screen with its Pause and speed buttons, the options screen with a click on every tab, a tick box, a combo
-- box and a list row, the volume sliders (clicked and dragged), APPLY, ACCEPT and BACK (with and without a changed value), a text box with typing, the Play
-- entry (new game screens) and the way back. Every step writes a `mark` line; the shipped Lua's calls to the sound surface are logged as `snd` probe rows
-- (the names the engine's FMOD calls cannot show). Pointer coordinates are window pixels; the game's pointer row is the host row minus one, so `move` adds one.
local SETTLE_MS = 1500
local main = MainScreen.instance
local mo, tabs

-- log of the Lua-visible sound calls (names, first argument, first return value), written as `snd` rows; wraps the instance methods in place
local LOGGED = { playUISound = true, stopUISound = true, setMusicState = true, setMusicWakeState = true, playSound = true, playSoundLocal = true,
	playSoundLooped = true, stopSound = true, stopSoundByName = true, PlayWorldSound = true, PlaySound = true, pauseSoundAndMusic = true,
	resumeSoundAndMusic = true, StopMusic = true, playMusic = true, setUiSoundMuted = true, setSoundVolume = true, setMusicVolume = true,
	setVehicleEngineVolume = true, setAmbientVolume = true, setOptionSoundVolume = true, setOptionMusicVolume = true, setOptionVehicleEngineVolume = true,
	setOptionAmbientVolume = true, setOptionJumpScareVolume = true, playAmbientSound = true, setParameterValueByName = true, playClip = true }
local function shown(v) local t = type(v) if t == "string" then return string.sub(v, 1, 48) elseif t == "number" or t == "boolean" then return v elseif v == nil then return "nil" end return t end
for cls, mt in pairs(__classmetatables) do
	local idx = rawget(mt, "__index")
	if type(idx) == "table" then
		local cname = string.gsub(string.gsub(tostring(cls), "^class ", ""), "^.*%.", "")
		local keys = {}
		for k, v in pairs(idx) do if LOGGED[k] and type(v) == "function" then keys[#keys + 1] = k end end
		for _, k in ipairs(keys) do
			local orig = idx[k]
			idx[k] = function(...)
				local r = orig(...)
				local _, a, b = ...
				P.emit("snd", { m = k, c = cname, a = shown(a), b = shown(b), r = shown(r) })
				return r
			end
		end
	end
end

local function mark(name) P.emit("mark", { name = name }) end
local function move(x, y) P.mouse(x, y + 1) end
local function step(name, action, wait)
	mark(name .. "_start")
	action()
	P.waitMs(wait or SETTLE_MS)
	mark(name .. "_end")
end
local function center(el) return el:getAbsoluteX() + el:getWidth() / 2, el:getAbsoluteY() + el:getHeight() / 2 end
local function moveTo(el) local x, y = center(el) move(x, y) end
local function clickEl(el) moveTo(el) P.waitMs(300) P.click(1) end
local EMPTY_X, EMPTY_Y = 700, 300
local function shake() move(EMPTY_X, EMPTY_Y) end
local function findAll(root, typeName, out, depth)
	out = out or {}
	depth = depth or 0
	if depth > 8 or not root then return out end
	local ok, children = pcall(function() return root:getChildren() end)
	if not ok or type(children) ~= "table" then return out end
	for _, child in pairs(children) do
		if child.Type == typeName then out[#out + 1] = child end
		findAll(child, typeName, out, depth + 1)
	end
	return out
end
-- an element is on the screen when it and every parent are visible and its middle lies inside the options tab panel
local function trulyVisible(el)
	local e = el
	while e do
		if e.getIsVisible and not e:getIsVisible() then return false end
		e = e.getParent and e:getParent() or nil
	end
	return true
end
local function visibleOnly(list)
	local out = {}
	for _, el in ipairs(list) do if trulyVisible(el) then out[#out + 1] = el end end
	return out
end
local function insideTabs(el)
	local cx, cy = center(el)
	return cx > tabs:getAbsoluteX() and cx < tabs:getAbsoluteX() + tabs:getWidth() and cy > tabs:getAbsoluteY() + tabs.tabHeight + 4 and cy < tabs:getAbsoluteY() + tabs:getHeight() - 4
end
local function onPage(list)
	local out = {}
	for _, el in ipairs(visibleOnly(list)) do if insideTabs(el) then out[#out + 1] = el end end
	return out
end

step("settle", function() end, 4000)

-- the pointer over the menu entries faster than the highlight sound is long: the earlier sound is still playing when the next one starts
local entries = {}
for _, name in ipairs({ "survivalOption", "optionsOption", "modsOption", "creditOption", "exitOption" }) do
	local b = main[name]
	if b and b:getIsVisible() then entries[#entries + 1] = b end
end
P.emit("entries", { n = #entries })
step("quick_sweep", function()
	for _, b in ipairs(entries) do moveTo(b) P.wait(5) end
end, 2500)
step("pointer_in_empty", shake)

-- the credits screen
step("click_credits", function() if main.creditOption then clickEl(main.creditOption) end end, 3000)
local credits = main.creditsScreen
step("hover_pause", function() if credits and credits.pauseButton then moveTo(credits.pauseButton) end end)
step("click_pause", function() if credits and credits.pauseButton then P.click(1) end end, 2000)
step("click_resume", function() if credits and credits.pauseButton then P.click(1) end end, 2000)
step("hover_speed", function() if credits and credits.speedButton then moveTo(credits.speedButton) end end)
step("click_speed", function() if credits and credits.speedButton then P.click(1) end end, 2000)
step("click_speed_again", function() if credits and credits.speedButton then P.click(1) end end, 2000)
step("esc_credits", function() P.key("esc") end, 3000)

-- the options screen
step("click_options", function() if main.optionsOption then clickEl(main.optionsOption) end end, 3000)
mo = main.mainOptions
tabs = mo and mo.tabs
local function tabCenter(i)
	local x0 = tabs:getAbsoluteX()
	for dx = 0, tabs:getWidth(), 3 do
		if tabs:getTabIndexAtX(dx) == i then
			for dx2 = dx, tabs:getWidth(), 3 do
				if tabs:getTabIndexAtX(dx2) ~= i then return x0 + (dx + dx2) / 2 end
			end
			return x0 + dx + 20
		end
	end
	return nil
end
local nTabs = tabs and tabs.viewList and #tabs.viewList or 0
P.emit("options_tabs", { n = nTabs })
for i = 1, nTabs do
	step("click_tab_" .. i, function()
		local x = tabCenter(i)
		if x then move(x, tabs:getAbsoluteY() + tabs.tabHeight / 2) P.waitMs(300) P.click(1) end
	end, 1800)
end

-- controls of the pages: a tick box and a combo box of the first page, the volume sliders of the audio page
local function activate(i)
	local x = tabCenter(i)
	if x then move(x, tabs:getAbsoluteY() + tabs.tabHeight / 2) P.waitMs(200) P.click(1) P.waitMs(800) end
end
step("page_1", function() activate(1) end, 800)
step("tick_box", function()
	local boxes = onPage(findAll(tabs, "ISTickBox"))
	P.emit("controls", { ticks = #boxes })
	local box = boxes[1]
	if box then move(box:getAbsoluteX() + 10, box:getAbsoluteY() + 10) P.waitMs(300) P.click(1) end
end)
step("tick_box_again", function()
	local boxes = onPage(findAll(tabs, "ISTickBox"))
	local box = boxes[1]
	if box then move(box:getAbsoluteX() + 10, box:getAbsoluteY() + 10) P.waitMs(300) P.click(1) end
end)
step("combo_open", function()
	local combos = onPage(findAll(tabs, "ISComboBox"))
	P.emit("controls", { combos = #combos })
	local combo = combos[1]
	if combo then moveTo(combo) P.waitMs(300) P.click(1) end
end)
step("combo_close_outside", function()
	move(EMPTY_X, EMPTY_Y) P.waitMs(300) P.click(1)
end)

local audioPage
for i = 1, nTabs do
	local v = tabs.viewList[i]
	local nm = v and v.name and string.lower(v.name) or ""
	if string.find(nm, "sound") or string.find(nm, "audio") then audioPage = i end
end
P.emit("audio_page", { index = audioPage })
local sliders = {}
local function findSliders() sliders = onPage(findAll(tabs, "ISVolumeControl")) P.emit("controls", { sliders = #sliders }) end
local function clickSlider(n, fraction)
	local s = sliders[n]
	if s then move(s:getAbsoluteX() + s:getWidth() * fraction, s:getAbsoluteY() + s:getHeight() / 2) P.waitMs(300) P.click(1) end
end
step("audio_page", function() if audioPage then activate(audioPage) end end, 800)
step("find_sliders", findSliders, 200)
step("slider_click", function() clickSlider(1, 0.3) end, 2000)
step("slider_drag", function()
	local s = sliders[2]
	if s then
		local y = s:getAbsoluteY() + s:getHeight() / 2
		move(s:getAbsoluteX() + s:getWidth() * 0.9, y) P.waitMs(300)
		P.mousedown(1)
		for i = 1, 8 do move(s:getAbsoluteX() + s:getWidth() * (0.9 - i * 0.1), y) P.wait(5) end
		P.mouseup(1)
	end
end, 2000)
step("slider_click_third", function() clickSlider(3, 0.5) end, 2000)
-- the music action style combo of the audio page: the choice reaches the sound engine on APPLY
local function audioCombo(n) local combos = onPage(findAll(tabs, "ISComboBox")) return combos[n] end
step("action_style_open", function()
	local combo = audioCombo(2)
	P.emit("controls", { audio_combo_options = combo and combo.options and #combo.options or 0, selected = combo and combo.selected })
	if combo then moveTo(combo) P.waitMs(300) P.click(1) end
end)
step("action_style_pick", function()
	local popup = ISComboBox and ISComboBox.SharedPopup
	if popup and popup:getIsVisible() then
		move(popup:getAbsoluteX() + 20, popup:getAbsoluteY() + (popup.itemheight or 20) * 1.5) P.waitMs(300) P.click(1)
	end
	local combo = audioCombo(2)
	P.emit("controls", { audio_combo_selected = combo and combo.selected })
end)
step("click_apply", function() if mo and mo.saveButton then clickEl(mo.saveButton) end end, 2500)
step("click_back_unchanged", function() if mo and mo.backButton then clickEl(mo.backButton) end end, 3000)
step("options_reopen", function() if main.optionsOption then clickEl(main.optionsOption) end end, 3000)
step("audio_page_again", function() if audioPage then activate(audioPage) end end, 800)
step("find_sliders_again", findSliders, 200)
step("slider_change_again", function() clickSlider(1, 0.9) end, 2000)
step("click_back_changed", function() if mo and mo.backButton then clickEl(mo.backButton) end end, 2500)
step("confirm_dialog", function()
	local modal = mo and mo.modal
	P.emit("modal", { present = modal ~= nil })
	if modal and modal.no then clickEl(modal.no) end
end, 3000)
step("options_reopen_again", function() if main.optionsOption then clickEl(main.optionsOption) end end, 3000)
step("click_accept", function() if mo and mo.acceptButton then clickEl(mo.acceptButton) end end, 3000)

-- a text box with typing
step("text_box_open", function()
	local box = ISTextBox:new(300, 200, 400, 140, "audio trace text box", "", nil, function() end)
	box:initialise()
	box:addToUIManager()
	main.audioTraceBox = box
end, 1500)
step("type_text", function() P.type("sound") end, 1500)
step("text_box_ok", function()
	local box = main.audioTraceBox
	if box and box.yes then clickEl(box.yes) end
end, 1500)
step("text_box_gone", function() local box = main.audioTraceBox if box and box:getIsVisible() then box:removeFromUIManager() end end, 800)

-- the Play entry and the screens after it
step("click_play", function() if main.survivalOption then clickEl(main.survivalOption) end end, 4000)
step("play_screen_back", function()
	local backs = {}
	for _, b in ipairs(visibleOnly(findAll(main, "ISButton"))) do if b.internal == "BACK" then backs[#backs + 1] = b end end
	P.emit("controls", { backs = #backs })
	if backs[1] then clickEl(backs[1]) else P.key("esc") end
end, 3000)
step("exit_idle", function() end, 2000)
mark("scenario_end")
