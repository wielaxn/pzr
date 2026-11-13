-- context: menu
-- The credits screen scrolled to the translator entries of the LOCALIZATION group, with English as the language: what the stock draws for names
-- and lines in other scripts (Japanese, Korean, Chinese, Russian, Thai, Polish and others). Spec: credits CR5/CR15, fonts-and-text F10 F17.
-- Public Lua API only: the screen is read through its own table fields (the text panel's wrapped lines and their positions).
local CREDITS_BUTTON_X, CREDITS_BUTTON_Y = 200, 607
local MENU_SETTLE_FRAMES = 30     -- the menu takes input after its first frames
local FADE_FRAMES = 100          -- the fade-in is 95 frames
local HEADING_Y = 40             -- the language heading is put at this y in the window
local SETTLE_FRAMES = 4
local LONG_LISTS = { Korean = true, Polski = true }
local LONG_SECOND_OFFSET_LINES = 14
-- The script file is read as bytes, so only ASCII names are written here; the accented names are found by their first code units.
local TARGETS = {
	{ "Japanese", function(n) return n == "Japanese" end },
	{ "Korean", function(n) return n == "Korean" end },
	{ "Chinese (Simplified)", function(n) return n == "Chinese (Simplified)" end },
	{ "Chinese (Traditional)", function(n) return n == "Chinese (Traditional)" end },
	{ "Russian", function(n) return n == "Russian" end },
	{ "Thai", function(n) return n == "Thai" end },
	{ "Polski", function(n) return n == "Polski" end },
	{ "Ukrainian", function(n) return n == "Ukrainian" end },
	{ "Turkce", function(n) return #n == 6 and n:sub(1, 1) == "T" and string.byte(n, 2) > 127 end },
	{ "Cestina", function(n) return #n == 7 and string.byte(n, 1) > 127 and n:sub(2, 3) == "es" end },
	{ "Romana", function(n) return #n == 6 and n:sub(1, 3) == "Rom" end },
	{ "Francais", function(n) return #n == 8 and n:sub(1, 3) == "Fra" end },
	{ "Magyar", function(n) return n == "Magyar" end },
	{ "Deutsch", function(n) return n == "Deutsch" end },
}

local function screen() return CreditsScreen.instance end

local function codes(s)
	local out = {}
	for i = 1, #s do out[#out + 1] = string.byte(s, i) end
	return out
end

local function isHigh(s)
	for i = 1, #s do if string.byte(s, i) > 127 then return true end end
	return false
end

local function slug(name) return (name:gsub("[^%w]", "_")) end

P.wait(MENU_SETTLE_FRAMES)
P.mouse(CREDITS_BUTTON_X, CREDITS_BUTTON_Y)
P.wait(3)
P.click(1)
P.wait(FADE_FRAMES)
local s = screen()
P.emit("opened", { visible = s:isVisible(), speed = s.richText.autoScrollSpeed, scroll = s.richText:getYScroll(), scrollHeight = s.richText:getScrollHeight() })
s:pause()
local rich = s.richText
P.wait(2)

local tm = getTextManager()
local languages = {}
for language, _ in pairs(CreditsRole.getTranslatorCredits()) do languages[tostring(language)] = true end

local headings, high = {}, {}
for i = 1, #rich.lines do
	local text = rich.lines[i]
	if languages[text] and headings[text] == nil then headings[text] = i end
	if isHigh(text) then
		high[#high + 1] = { i = i, y = rich.lineY[i], x = rich.lineX[i], len = #text, text = text, codes = codes(text), width_medium = tm:MeasureStringX(UIFont.Medium, text), width_small = tm:MeasureStringX(UIFont.Small, text) }
	end
end
local headingRows = {}
for name, i in pairs(headings) do headingRows[#headingRows + 1] = { name = name, i = i, y = rich.lineY[i] } end
table.sort(headingRows, function(a, b) return a.i < b.i end)
P.emit("layout", { lines = #rich.lines, scrollHeight = rich:getScrollHeight(), headings = headingRows, highLines = high, mediumHeight = tm:getFontHeight(UIFont.Medium) })

local function shotAt(name, lineIndex, tag)
	local y = rich.lineY[lineIndex]
	rich:setYScroll(-(y - HEADING_Y))
	P.wait(SETTLE_FRAMES)
	P.emit("shot_at", { name = name, tag = tag, line = lineIndex, lineY = y, scroll = rich:getYScroll(), speed = rich.autoScrollSpeed })
	P.shot("tr_" .. slug(name) .. tag)
end

for _, target in ipairs(TARGETS) do
	local name, matches = target[1], target[2]
	local i
	for heading, index in pairs(headings) do if matches(heading) then i = index end end
	if i then
		shotAt(name, i, "")
		if LONG_LISTS[name] then shotAt(name, i + LONG_SECOND_OFFSET_LINES, "_b") end
	else
		P.emit("missing_heading", { name = name })
	end
end
P.wait(2)
P.key("Escape")
P.wait(10)
