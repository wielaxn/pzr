-- pzr engine script (written for this project; not game material)
-- The theme of pzr.ui: the font of each role, the unit `u` (the line height of the body font) and the metrics that follow from it, and the colour
-- tokens of the two themes (spec/ui/debug-framework.md DF11). Everything here is ours; the colours are defaults the owner may change.

pzr.ui = pzr.ui or {}
local ui = pzr.ui

local FONT_ROLES = { "body", "title", "mono" }

local function opaque(r, g, b) return { r, g, b, 1 } end

ui.themes = {
	dark = {
		window_bg = { 0.08, 0.09, 0.11, 0.92 },
		title_active = opaque(0.16, 0.20, 0.30),
		title_inactive = opaque(0.12, 0.13, 0.16),
		border = opaque(0.35, 0.38, 0.45),
		text = opaque(0.92, 0.93, 0.95),
		text_dim = opaque(0.65, 0.68, 0.74),
		accent = opaque(0.30, 0.60, 0.95),
		button_rest = opaque(0.20, 0.22, 0.27),
		button_hover = opaque(0.27, 0.30, 0.37),
		button_down = opaque(0.15, 0.17, 0.22),
		button_disabled = opaque(0.14, 0.15, 0.18),
		field_bg = opaque(0.05, 0.06, 0.08),
		selected_row = opaque(0.18, 0.30, 0.50),
		alternate_row = opaque(0.11, 0.12, 0.15),
		ok = opaque(0.35, 0.80, 0.45),
		warning = opaque(0.95, 0.75, 0.25),
		error = opaque(0.98, 0.42, 0.40),
		plot = {
			opaque(0.30, 0.60, 0.95), opaque(0.95, 0.60, 0.20), opaque(0.40, 0.80, 0.45), opaque(0.90, 0.40, 0.45),
			opaque(0.70, 0.55, 0.95), opaque(0.35, 0.80, 0.85), opaque(0.95, 0.85, 0.35), opaque(0.75, 0.75, 0.80),
		},
		overlay_dim = { 0, 0, 0, 0.55 },
	},
	light = {
		window_bg = { 0.95, 0.95, 0.96, 0.96 },
		title_active = opaque(0.70, 0.78, 0.92),
		title_inactive = opaque(0.82, 0.84, 0.88),
		border = opaque(0.45, 0.48, 0.55),
		text = opaque(0.08, 0.09, 0.11),
		text_dim = opaque(0.30, 0.32, 0.38),
		accent = opaque(0.10, 0.35, 0.75),
		button_rest = opaque(0.82, 0.84, 0.88),
		button_hover = opaque(0.74, 0.77, 0.84),
		button_down = opaque(0.66, 0.70, 0.78),
		button_disabled = opaque(0.88, 0.89, 0.91),
		field_bg = opaque(1.00, 1.00, 1.00),
		selected_row = opaque(0.62, 0.74, 0.94),
		alternate_row = opaque(0.90, 0.91, 0.93),
		ok = opaque(0.05, 0.40, 0.12),
		warning = opaque(0.55, 0.33, 0.00),
		error = opaque(0.75, 0.10, 0.10),
		plot = {
			opaque(0.10, 0.35, 0.75), opaque(0.80, 0.40, 0.05), opaque(0.10, 0.50, 0.20), opaque(0.75, 0.15, 0.20),
			opaque(0.45, 0.30, 0.75), opaque(0.05, 0.50, 0.55), opaque(0.60, 0.50, 0.00), opaque(0.35, 0.35, 0.40),
		},
		overlay_dim = { 1, 1, 1, 0.55 },
	},
}

-- The token pairs that must read at a contrast of 4.5 to 1 in both themes: a text colour and what it is drawn on.
ui.contrast_pairs = {
	{ "text", "window_bg" }, { "text", "button_rest" }, { "text", "button_hover" }, { "text", "button_down" },
	{ "text", "field_bg" }, { "text", "selected_row" }, { "text", "alternate_row" }, { "text", "title_active" },
	{ "text", "title_inactive" }, { "text_dim", "window_bg" }, { "text_dim", "field_bg" }, { "text_dim", "button_disabled" },
	{ "accent", "window_bg" }, { "ok", "window_bg" }, { "warning", "window_bg" }, { "error", "window_bg" },
}

local function channel_light(c)
	if c <= 0.03928 then return c / 12.92 end
	return ((c + 0.055) / 1.055) ^ 2.4
end

local function luminance(colour)
	return 0.2126 * channel_light(colour[1]) + 0.7152 * channel_light(colour[2]) + 0.0722 * channel_light(colour[3])
end

--- The contrast ratio of two colours, 1 to 21.
function ui.contrast(a, b)
	local la, lb = luminance(a), luminance(b)
	if la < lb then la, lb = lb, la end
	return (la + 0.05) / (lb + 0.05)
end

--- Whether the stock's fonts are loaded: the stock's font enumeration then has the value `Small` with a height.
local function stock_fonts_loaded()
	local ok, loaded = pcall(function()
		return UIFont ~= nil and UIFont.Small ~= nil and getTextManager():getFontHeight(UIFont.Small) > 0
	end)
	return ok and loaded
end

--- The built-in font for a size level of the font option (levels 1 and 2 give the first scale, 3 to 5 the second) times the framework's own scale,
--- kept inside the three scales the font has.
local function builtin_font(font_level, scale)
	local steps = (font_level >= 3) and 2 or 1
	local number = math.min(3, math.max(1, steps * scale))
	return PzrFont["Builtin" .. number]
end

local function font_for_role(role, font_level, scale)
	if stock_fonts_loaded() then
		if role == "title" then return UIFont.Medium end
		if role == "mono" then return UIFont.Code or UIFont.Small end
		return UIFont.Small
	end
	return builtin_font(font_level, scale)
end

--- The metrics that follow from the unit `u`, in whole pixels (spec DF11).
local function metrics_for(u)
	return {
		u = u,
		row_height = u + 4,
		padding = math.floor(u / 2),
		gap = math.max(2, math.floor(u / 4)),
		title_bar = u + 8,
		border = 1,
		scrollbar = math.max(10, math.floor(u * 3 / 4)),
		handle_min = 2 * u,
		grip = u,
		edge = 4,
		snap = 8,
	}
end

ui.metrics_for = metrics_for

local theme = { name = "dark", scale = 1, font_level = 1 }
ui.theme = theme

--- Sets the theme, the framework's scale (1 to 3) and the size level of the font option (1 to 5), and works out the fonts and the metrics again.
function theme.configure(settings)
	settings = settings or {}
	theme.name = (ui.themes[settings.theme or theme.name] and (settings.theme or theme.name)) or "dark"
	theme.scale = math.min(3, math.max(1, math.floor(settings.scale or theme.scale)))
	theme.font_level = math.min(5, math.max(1, math.floor(settings.font_level or theme.font_level)))
	theme.colours = ui.themes[theme.name]
	theme.fonts = {}
	for _, role in ipairs(FONT_ROLES) do
		theme.fonts[role] = font_for_role(role, theme.font_level, theme.scale)
	end
	if ui.text then ui.text.forget() end
	local line = getTextManager():getFontHeight(theme.fonts.body)
	theme.metrics = metrics_for(line)
	return theme
end

--- The colour token as four numbers: red, green, blue and alpha.
function theme.colour(token)
	return theme.colours[token]
end

theme.configure({})
