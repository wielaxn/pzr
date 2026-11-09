-- context: menu
-- Reads font line heights, fixed heights, widths of fixed strings, size option values. Spec: spec/ui/fonts-and-text.md F3 F7 F8 F9 F16 F20.
local tm = getTextManager()
local function try(f, ...)
	local ok, v = pcall(f, ...)
	if ok then return v end
	return "ERR"
end
local names = {"Small","Medium","Large","Massive","MainMenu1","MainMenu2","Cred1","Cred2","NewSmall","NewMedium","NewLarge","Code","CodeSmall","CodeMedium","CodeLarge","MediumNew","AutoNormSmall","AutoNormMedium","AutoNormLarge","Dialogue","Intro","Handwritten","DebugConsole","Title","SdfRegular","SdfBold","SdfItalic","SdfBoldItalic","SdfOldRegular","SdfOldBold","SdfOldItalic","SdfOldBoldItalic","SdfRobertoSans","SdfCaveat"}
local core = getCore()
P.emit("font_options", {
	fontSize = core:getOptionFontSize(), fontSizeReal = core:getOptionFontSizeReal(),
	screenW = core:getScreenWidth(), screenH = core:getScreenHeight(),
	dyslexic = core:getOptionEnableDyslexicFont() and true or false,
	nonEnglishFonts = tm:isUsingNonEnglishFonts() and true or false,
	language = core:getOptionLanguageName(), count = #names,
})
local samples = {"", " ", "A", "i", "W", "AV", "To", "Ay", "iii", "WWW", "Hello World", "Hello\nWorld", "line\n", "\n", "\n\n", "a\9b", "a\13b", "a  b", "Wide line one\nShort", "Short\nWide line two is longer"}
for i, n in ipairs(names) do
	local f = UIFont[n]
	local widths, heights, reals, offs, centres = {}, {}, {}, {}, {}
	for j, s in ipairs(samples) do
		widths[j] = try(tm.MeasureStringX, tm, f, s)
		heights[j] = try(tm.MeasureStringY, tm, f, s)
		reals[j] = try(tm.MeasureStringYReal, tm, f, s)
		offs[j] = try(tm.MeasureStringYOffset, tm, f, s)
		centres[j] = try(tm.CentreStringYOffset, tm, f, s)
	end
	P.emit("font", {name = n, lineHeight = try(tm.getFontHeight, tm, f), fixed = try(tm.MeasureFont, tm, f),
		sdf = try(tm.isSdf, tm, f) and true or false, widths = widths, heights = heights, reals = reals, offsets = offs, centres = centres})
end
-- nil font and nil text
P.emit("nil_args", {w_nilfont = try(tm.MeasureStringX, tm, nil, "Hello"), w_niltext = try(tm.MeasureStringX, tm, UIFont.Small, nil),
	h_nilfont = try(tm.MeasureStringY, tm, nil, "Hello"), h_niltext = try(tm.MeasureStringY, tm, UIFont.Small, nil)})
-- the normal fonts 11..24
local nl = {}
for pt = 11, 24 do
	local f = try(tm.getNormalFromFontSize, tm, pt)
	nl[#nl + 1] = (f ~= "ERR" and f) and f:getLineHeight() or -1
end
P.emit("normal_fonts", {heights = nl})
-- font objects: same object for same files?
local a, b = tm:getFontFromEnum(UIFont.Small), tm:getFontFromEnum(UIFont.NewSmall)
P.emit("identity", {small_newsmall = rawequal(a, b), small_nil = rawequal(a, tm:getFontFromEnum(UIFont.MediumNew)),
	small_autonorm = rawequal(a, tm:getFontFromEnum(UIFont.AutoNormSmall))})
local all = ArrayList.new()
tm:getAllFonts(all)
local sorted = {}
for i = 0, all:size() - 1 do sorted[#sorted + 1] = tostring(all:get(i)) end
P.emit("all_fonts", {count = all:size(), names = sorted})
