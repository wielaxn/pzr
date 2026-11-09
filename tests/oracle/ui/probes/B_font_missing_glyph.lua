-- context: menu
-- Measures and draws strings with characters a font may lack. Spec: fonts-and-text F7 F10 F17 F18, translations L3 L4.
local tm = getTextManager()
local function try(f, ...)
	local ok, v = pcall(f, ...)
	if ok then return v end
	return "ERR"
end
-- Each entry is a Lua string; the source file is UTF-8, len tells how the runtime read it.
local samples = {
	{"ascii", "ABC"}, {"q", "?"}, {"e_acute", "\195\169"}, {"latin_ext_A", "\196\128"}, {"euro", "\226\130\172"},
	{"ellipsis", "\226\128\166"}, {"cyrillic_ya", "\209\143"}, {"cjk_zhong", "\228\184\173"}, {"arabic_alef", "\216\167"},
	{"heart", "\226\157\164"}, {"emoji", "\240\159\152\128"}, {"nbsp", "\194\160"}, {"zwsp", "\226\128\139"},
	{"tab", "a\9b"}, {"cr", "a\13b"}, {"del", "a\127b"}, {"c1", "a\194\128b"}, {"mix", "A\228\184\173B"},
}
local fonts = {"Small", "Medium", "Dialogue", "Code", "Handwritten", "MainMenu1", "Massive"}
for _, fn in ipairs(fonts) do
	local f = UIFont[fn]
	local w = {}
	for i, s in ipairs(samples) do w[i] = try(tm.MeasureStringX, tm, f, s[2]) end
	P.emit("glyph_widths", {font = fn, names = (function() local t = {} for i, s in ipairs(samples) do t[i] = s[1] .. ":" .. string.len(s[2]) end return t end)(), widths = w})
end
local panel = ISPanel:new(0, 0, getCore():getScreenWidth(), getCore():getScreenHeight())
panel.backgroundColor = {r = 0.2, g = 0.2, b = 0.2, a = 1}
panel.borderColor = {r = 0, g = 0, b = 0, a = 0}
function panel:render()
	for i, s in ipairs(samples) do
		local y = 8 + (i - 1) * 24
		self:drawText("|" .. s[2] .. "|", 16, y, 1, 1, 1, 1, UIFont.Small)
		self:drawText("|" .. s[2] .. "|", 160, y, 1, 1, 1, 1, UIFont.Medium)
		self:drawRect(300, y, try(tm.MeasureStringX, tm, UIFont.Small, "|" .. s[2] .. "|"), 2, 1, 1, 0, 0)
	end
end
panel:initialise() panel:instantiate() panel:addToUIManager()
P.wait(5)
P.shot("missing_glyphs_small_medium")
panel:removeFromUIManager()
