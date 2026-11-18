-- pzr engine script (written for this project; not game material)
-- The text calls of pzr.ui: widths measured by the engine's text manager and kept in a cache keyed by the font and the string, emptied when the
-- font changes (spec/ui/debug-framework.md DF9).

local ui = pzr.ui
local text = {}
ui.text = text

local widths = {}
local MAX_CACHED = 4096
local cached = 0

--- Forgets every cached width (the font changed).
function text.forget()
	widths = {}
	cached = 0
end

local function font_key(font)
	return tostring(font)
end

--- The width of a string in a font, in pixels.
function text.width(font, string)
	local key = font_key(font)
	local by_font = widths[key]
	if not by_font then
		by_font = {}
		widths[key] = by_font
	end
	local width = by_font[string]
	if width == nil then
		width = getTextManager():MeasureStringX(font, string)
		if cached >= MAX_CACHED then text.forget() by_font = {} widths[key] = by_font end
		by_font[string] = width
		cached = cached + 1
	end
	return width
end

--- The height of one line of a font.
function text.line_height(font)
	return getTextManager():getFontHeight(font)
end

--- The width and the height of a string that may hold line breaks.
function text.size(font, string)
	local lines, widest = 0, 0
	for line in (string .. "\n"):gmatch("(.-)\n") do
		lines = lines + 1
		widest = math.max(widest, text.width(font, line))
	end
	return widest, lines * text.line_height(font)
end

--- The string cut to fit a width, with three dots at the end when something was cut.
function text.fit(font, string, width)
	if text.width(font, string) <= width then return string end
	local dots = "..."
	local available = width - text.width(font, dots)
	if available <= 0 then return "" end
	local cut = #string
	while cut > 0 and text.width(font, string:sub(1, cut)) > available do cut = cut - 1 end
	return string:sub(1, cut) .. dots
end
