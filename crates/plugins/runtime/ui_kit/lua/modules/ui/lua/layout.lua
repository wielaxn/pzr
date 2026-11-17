-- pzr engine script (written for this project; not game material)
-- The two-pass layout of containers (spec/ui/debug-framework.md DF9). Measure, bottom up: each widget answers its content size. Arrange, top down:
-- along the main axis the fixed sizes are taken first, then the content sizes, and the space that is left is shared among the `fill` children by
-- weight, the remainder pixels one each to the first fill children; every size is clamped to its minimum and maximum; on the cross axis a child is
-- `start`, `center`, `end` or `stretch`. All values are whole pixels.

local ui = pzr.ui
local layout = {}
ui.layout = layout

local AXES = {
	column = { main = "h", cross = "w", main_pos = "y", cross_pos = "x" },
	row = { main = "w", cross = "h", main_pos = "x", cross_pos = "y" },
}

local SPEC = { w = "width", h = "height" }
local LOW = { w = "min_width", h = "min_height" }
local HIGH = { w = "max_width", h = "max_height" }

local function clamp(value, low, high)
	if low and value < low then value = low end
	if high and value > high then value = high end
	return value
end
layout.clamp = clamp

--- Measures a widget: its content size, kept on the widget for this pass.
function layout.measure(widget)
	widget.cw, widget.ch = widget:content_size()
end

--- The size a widget asks for on an axis (`"w"` or `"h"`): the number it was given, else its content size, kept between its limits.
function layout.preferred(widget, axis)
	local spec = widget[SPEC[axis]]
	local content = (axis == "w") and widget.cw or widget.ch
	local wanted = (type(spec) == "number") and spec or (content or 0)
	return clamp(wanted, widget[LOW[axis]], widget[HIGH[axis]])
end

local function visible_children(box)
	local list = {}
	for _, child in ipairs(box.children) do
		if child:get("visible") ~= false then list[#list + 1] = child end
	end
	return list
end

--- The sizes of the children along the main axis: the fixed and content ones as asked, the fill ones sharing what is left by weight.
local function main_sizes(children, axis, extent, gap)
	local sizes, fills, total_weight = {}, {}, 0
	local used = gap * math.max(0, #children - 1)
	for i, child in ipairs(children) do
		used = used + 2 * child.margin
		if child[SPEC[axis]] == "fill" then
			fills[#fills + 1] = i
			total_weight = total_weight + math.max(1, math.floor(child.weight))
		else
			sizes[i] = layout.preferred(child, axis)
			used = used + sizes[i]
		end
	end
	local remaining = math.max(0, extent - used)
	local given = 0
	for _, i in ipairs(fills) do
		local share = math.floor(remaining * math.max(1, math.floor(children[i].weight)) / total_weight)
		sizes[i] = share
		given = given + share
	end
	local leftover = remaining - given
	for _, i in ipairs(fills) do
		if leftover <= 0 then break end
		sizes[i] = sizes[i] + 1
		leftover = leftover - 1
	end
	for _, i in ipairs(fills) do
		sizes[i] = clamp(sizes[i], children[i][LOW[axis]], children[i][HIGH[axis]])
	end
	return sizes
end

local function cross_size(child, axis, extent, align)
	local spec = child[SPEC[axis]]
	if type(spec) ~= "number" and (spec == "fill" or align == "stretch") then
		return clamp(extent - 2 * child.margin, child[LOW[axis]], child[HIGH[axis]])
	end
	return layout.preferred(child, axis)
end

local function cross_offset(align, extent, size, margin)
	if align == "center" then return math.floor((extent - size) / 2) end
	if align == "end" then return extent - size - margin end
	return margin
end

--- Places a widget at a rectangle of its parent's space and lets it arrange what it holds.
function layout.place(widget, x, y, w, h)
	widget.x, widget.y, widget.w, widget.h = x, y, w, h
	widget:layout()
end

--- Arranges the visible children of a `column` or `row` box inside the rectangle (ix, iy, iw, ih) of the box's own space.
function layout.arrange_box(box, ix, iy, iw, ih)
	local axes = AXES[box.dir]
	local children = visible_children(box)
	local main_extent = (axes.main == "w") and iw or ih
	local cross_extent = (axes.cross == "w") and iw or ih
	local sizes = main_sizes(children, axes.main, main_extent, box.gap)
	local at = 0
	for i, child in ipairs(children) do
		local align = child.align or box.align
		local across = cross_size(child, axes.cross, cross_extent, align)
		local main_at = at + child.margin
		local cross_at = cross_offset(align, cross_extent, across, child.margin)
		local rect = {}
		rect[axes.main_pos] = ((axes.main_pos == "x") and ix or iy) + main_at
		rect[axes.cross_pos] = ((axes.cross_pos == "x") and ix or iy) + cross_at
		rect[axes.main] = sizes[i]
		rect[axes.cross] = across
		layout.place(child, rect.x, rect.y, rect.w, rect.h)
		at = at + sizes[i] + 2 * child.margin + box.gap
	end
end

--- The content size of a `column` or `row` box without its own padding: the children's preferred sizes with margins and gaps.
function layout.content_of_box(box)
	local axes = AXES[box.dir]
	local children = visible_children(box)
	local main, cross = 0, 0
	for _, child in ipairs(children) do
		layout.measure(child)
		local along = layout.preferred(child, axes.main) + 2 * child.margin
		local across = layout.preferred(child, axes.cross) + 2 * child.margin
		main = main + along
		cross = math.max(cross, across)
	end
	main = main + box.gap * math.max(0, #children - 1)
	if axes.main == "w" then return main, cross end
	return cross, main
end
