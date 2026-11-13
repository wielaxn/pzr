-- context: menu
-- The credits screen: the lists it shows (roles, names, translators) and how its text scrolls, frame by frame, from the CREDITS button through the pause and speed buttons,
-- the wheel, the keys, a click outside, and the way back. Public Lua API only: the screen is read through its own table fields and its text panel.
local CREDITS_BUTTON_X, CREDITS_BUTTON_Y = 200, 607     -- the menu's CREDITS entry at 1280 by 720
local DENSE_FRAMES = 240          -- one row a frame
local SPARSE_FRAMES = 300         -- then one row every SPARSE_STEP frames
local SPARSE_STEP = 30

local function list(javaList)
	local rows = {}
	if javaList == nil then return rows end
	for i = 0, javaList:size() - 1 do rows[#rows + 1] = javaList:get(i) end
	return rows
end

local function creditsData()
	local groups = {}
	for _, group in ipairs(list(CreditsRoleGroup.getAll())) do
		local roles = {}
		for _, role in ipairs(list(group:getRoles())) do
			local names = {}
			for _, name in ipairs(list(role:getNames())) do names[#names + 1] = tostring(name:getName()) end
			roles[#roles + 1] = { title = tostring(role:getTitle()), names = names, constant = tostring(role), name = tostring(role:name()), ordinal = role:ordinal(), is_table_constant = (CreditsRole[tostring(role)] == role) }
		end
		groups[#groups + 1] = { title = tostring(group:getTitle()), logo = tostring(group:getLogo()), roles = roles, constant = tostring(group), ordinal = group:ordinal(), is_table_constant = (CreditsRoleGroup[tostring(group)] == group) }
	end
	local translators = {}
	for _, name in ipairs(list(CreditsRole.getTranslatorCreditsList(Translator.getLanguage()))) do translators[#translators + 1] = tostring(name) end
	local byLanguage = {}
	for language, names in pairs(CreditsRole.getTranslatorCredits()) do
		local rows = {}
		for _, name in ipairs(list(names)) do rows[#rows + 1] = tostring(name) end
		byLanguage[#byLanguage + 1] = tostring(language) .. "|" .. table.concat(rows, "|")
	end
	table.sort(byLanguage)
	return { groups = groups, translators = translators, translatorsByLanguage = byLanguage }
end

local function screen() return CreditsScreen.instance end

local function scalars(tbl)
	local out = {}
	for key, value in pairs(tbl) do
		local kind = type(value)
		if kind == "number" or kind == "boolean" then out[tostring(key)] = value
		elseif kind == "string" and #value < 80 then out[tostring(key)] = value end
	end
	return out
end

local function snapshot()
	local s = screen()
	local rich = s.richText
	return {
		visible = s:isVisible(),
		screen = scalars(s),
		rich = scalars(rich),
		richScroll = rich:getYScroll(),
		richScrollHeight = rich:getScrollHeight(),
		richTextLength = #rich.text,
		richLines = rich.lines and #rich.lines or -1,
		pause = scalars(s.pauseButton),
		speed = scalars(s.speedButton),
		quit = scalars(s.richTextQuit),
	}
end

local function sampleEveryFrame(tag, frames)
	for i = 1, frames do
		P.emit(tag, { i = i, snapshot = snapshot() })
		P.wait(1)
	end
end

local function sampleSparse(tag, frames, step)
	for i = 1, frames, step do
		P.emit(tag, { i = i, snapshot = snapshot() })
		P.wait(step)
	end
end

local function openCredits()
	P.mouse(CREDITS_BUTTON_X, CREDITS_BUTTON_Y)
	P.wait(3)
	P.click(1)
	P.wait(2)
end


local function centreOf(button)
	return button:getAbsoluteX() + button:getWidth() / 2, button:getAbsoluteY() + button:getHeight() / 2
end

local function clickButton(button)
	local x, y = centreOf(button.javaObject or button)
	P.mouse(x, y)
	P.wait(3)
	P.click(1)
	P.wait(2)
end

local function afterEach(tag, frames, step)
	sampleSparse(tag, frames, step)
end

local END_LEAD = 900          -- the jump leaves this many pixels of text before the end
local END_FRAMES = 1500
local END_STEP = 10
local PRESS_FRAMES = 20
local function pressAndWatch(tag, press)
	P.emit(tag .. "_before", { snapshot = snapshot() })
	press()
	sampleSparse(tag .. "_after", PRESS_FRAMES, 5)
end

local function buttons()
	return screen().pauseButton, screen().speedButton
end

local function jumpNearEnd()
	local rich = screen().richText
	rich:setYScroll(-(rich:getScrollHeight() - END_LEAD))
end

P.wait(2)
P.emit("data", creditsData())
openCredits()
P.emit("opened", { snapshot = snapshot() })
sampleEveryFrame("dense", DENSE_FRAMES)
sampleSparse("sparse", SPARSE_FRAMES, SPARSE_STEP)
P.shot("credits_scrolled")

local pause, speed = buttons()
pressAndWatch("pause", function() clickButton(pause) end)
pressAndWatch("unpause", function() clickButton(pause) end)
pressAndWatch("speed1", function() clickButton(speed) end)
pressAndWatch("speed2", function() clickButton(speed) end)
pressAndWatch("speed3", function() clickButton(speed) end)
pressAndWatch("speed4", function() clickButton(speed) end)
pressAndWatch("speed5", function() clickButton(speed) end)
pressAndWatch("wheel_up", function() P.wheel(1) end)
pressAndWatch("wheel_down", function() P.wheel(-1) end)
for _, key in ipairs({ "space", "p", "Return", "Left", "Right", "Tab" }) do
	pressAndWatch("key_" .. key, function() P.key(key) end)
end
pressAndWatch("click_outside", function() P.mouse(640, 300) P.wait(3) P.click(1) end)
P.emit("before_end", { snapshot = snapshot() })
pressAndWatch("speed_back_to_forward", function() clickButton(speed) end)
jumpNearEnd()
sampleSparse("near_end", END_FRAMES, END_STEP)
P.shot("credits_end")
P.mouse(640, 300)
P.wait(2)
P.key("Escape")
P.wait(30)
local roots = UIManager.getUI()
local names = {}
for i = 0, roots:size() - 1 do names[#names + 1] = tostring(roots:get(i):getUIName()) .. (roots:get(i):isVisible() and "" or "(hidden)") end
P.emit("after_escape", { roots = names, creditsVisible = screen():isVisible() })
P.emit("end_of_run", { snapshot = snapshot() })
