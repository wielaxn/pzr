-- pzr engine script (written for this project; not game material)
-- The drawing helpers over a root element: flat rectangles, borders, text, the drawn glyphs and the clip. Everything is made of the element's own draw
-- calls (rectangles and text), so the library has no texture and needs no file of the install (spec/ui/debug-framework.md FB3).

local ui = pzr.ui
local draw = {}
ui.draw = draw

--- A flat rectangle in a colour token value; `alpha` multiplies the colour's own.
function draw.fill(el, x, y, w, h, colour, alpha)
	if w <= 0 or h <= 0 then return end
	el:DrawTextureScaledColor(nil, x, y, w, h, colour[1], colour[2], colour[3], (colour[4] or 1) * (alpha or 1))
end

--- The one-pixel frame of a rectangle.
function draw.border(el, x, y, w, h, colour)
	draw.fill(el, x, y, w, 1, colour)
	draw.fill(el, x, y + h - 1, w, 1, colour)
	draw.fill(el, x, y + 1, 1, h - 2, colour)
	draw.fill(el, x + w - 1, y + 1, 1, h - 2, colour)
end

--- A text at its left end.
function draw.text(el, font, string, x, y, colour)
	el:DrawText(font, string, x, y, colour[1], colour[2], colour[3], colour[4] or 1)
end

--- A text centred on x.
function draw.text_centre(el, font, string, x, y, colour)
	el:DrawTextCentre(font, string, x, y, colour[1], colour[2], colour[3], colour[4] or 1)
end

local GLYPHS = {}

function GLYPHS.close(el, x, y, n, colour)
	local thickness = math.max(1, math.floor(n / 6))
	for i = 0, n - 1 do
		draw.fill(el, x + i, y + i, thickness, thickness, colour)
		draw.fill(el, x + n - 1 - i, y + i, thickness, thickness, colour)
	end
end

function GLYPHS.plus(el, x, y, n, colour)
	local thickness = math.max(1, math.floor(n / 6))
	draw.fill(el, x, y + math.floor((n - thickness) / 2), n, thickness, colour)
	draw.fill(el, x + math.floor((n - thickness) / 2), y, thickness, n, colour)
end

function GLYPHS.minus(el, x, y, n, colour)
	local thickness = math.max(1, math.floor(n / 6))
	draw.fill(el, x, y + math.floor((n - thickness) / 2), n, thickness, colour)
end

local function arrow(el, x, y, n, colour, along_y, flip)
	local half = math.floor(n / 2)
	for i = 0, half - 1 do
		local length = (i * 2) + 1
		local offset = flip and (half - 1 - i) or i
		if along_y then
			draw.fill(el, x + half - i, y + offset + math.floor(n / 4), length, 1, colour)
		else
			draw.fill(el, x + offset + math.floor(n / 4), y + half - i, 1, length, colour)
		end
	end
end

function GLYPHS.up(el, x, y, n, colour) arrow(el, x, y, n, colour, true, false) end
function GLYPHS.down(el, x, y, n, colour) arrow(el, x, y, n, colour, true, true) end
function GLYPHS.left(el, x, y, n, colour) arrow(el, x, y, n, colour, false, false) end
function GLYPHS.right(el, x, y, n, colour) arrow(el, x, y, n, colour, false, true) end

function GLYPHS.check(el, x, y, n, colour)
	local thickness = math.max(1, math.floor(n / 6))
	local third = math.floor(n / 3)
	for i = 0, third - 1 do draw.fill(el, x + i, y + third + i, thickness, thickness, colour) end
	for i = 0, n - third - 1 do draw.fill(el, x + third + i, y + n - 1 - i - thickness, thickness, thickness, colour) end
end

function GLYPHS.gear(el, x, y, n, colour)
	local inset = math.floor(n / 4)
	draw.border(el, x + inset, y + inset, n - 2 * inset, n - 2 * inset, colour)
	draw.fill(el, x + math.floor(n / 2) - 1, y, 2, n, colour)
	draw.fill(el, x, y + math.floor(n / 2) - 1, n, 2, colour)
end

--- A glyph of the names `close`, `plus`, `minus`, `up`, `down`, `left`, `right`, `check` and `gear`, in a box of n pixels.
function draw.glyph(el, name, x, y, n, colour)
	local make = GLYPHS[name]
	if make then make(el, x, y, n, colour) end
end

--- Runs `fn` inside a clip rectangle. The clip is always cleared again, even when `fn` raises (an unpaired clip blacks out the frames that follow,
--- spec DF7); the raise goes on to the caller's protected call.
function draw.with_clip(el, x, y, w, h, fn, ...)
	el:setStencilRect(x, y, math.max(0, w), math.max(0, h))
	local ok, err = pcall(fn, ...)
	el:clearStencilRect()
	if not ok then error(err, 0) end
end
