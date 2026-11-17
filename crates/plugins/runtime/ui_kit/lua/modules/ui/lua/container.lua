-- pzr engine script (written for this project; not game material)
-- The containers: `column` and `row` (children one after another), `panel` (a column with an optional frame and title). They own a list of children
-- and the rules of layout.lua (spec/ui/debug-framework.md A2, A3).

local ui = pzr.ui
local Widget = ui.Widget

local Container = ui.class(Widget)
ui.Container = Container

local function metrics() return ui.theme.metrics end

--- Makes a container of the direction `dir` from a table of fields; the children are the array part of the table or its `children` field.
function Container.make(class, dir, fields)
	fields = fields or {}
	local children = fields.children or {}
	for i, child in ipairs(fields) do
		children[#children + 1] = child
		fields[i] = nil
	end
	fields.children = {}
	local box = Widget.make(class, fields)
	box.dir = box.dir or dir
	box.align = box.align or "stretch"
	for _, child in ipairs(children) do box:add(child) end
	return box
end

--- Appends a child.
function Container:add(child)
	child.parent = self
	self.children[#self.children + 1] = child
	return child
end

--- Takes a child out.
function Container:remove(child)
	for i, other in ipairs(self.children) do
		if other == child then
			table.remove(self.children, i)
			child.parent = nil
			return
		end
	end
end

function Container:gap_pixels()
	if self.gap == nil then return metrics().gap end
	return self.gap
end

--- The space between the container's rectangle and its children: the padding, the frame, and the title row of a panel.
function Container:insets()
	local pad = self:get("padding") or 0
	local border = self.border and metrics().border or 0
	local top = pad + border
	if self.title then top = top + ui.text.line_height(ui.theme.fonts.body) + metrics().gap end
	return pad + border, top, pad + border, pad + border
end

function Container:content_size()
	self.gap = self:gap_pixels()
	local width, height = ui.layout.content_of_box(self)
	local left, top, right, bottom = self:insets()
	local w, h = width + left + right, height + top + bottom
	if self.title then w = math.max(w, ui.text.width(ui.theme.fonts.body, self.title) + left + right) end
	return w, h
end

function Container:layout()
	self.gap = self:gap_pixels()
	local left, top, right, bottom = self:insets()
	ui.layout.arrange_box(self, left, top, self.w - left - right, self.h - top - bottom)
end

function Container:draw(ctx)
	local theme = ui.theme
	local x, y = ctx.ox + self.x, ctx.oy + self.y
	if self.background then ui.draw.fill(ctx.el, x, y, self.w, self.h, theme.colour(self.background)) end
	if self.border then ui.draw.border(ctx.el, x, y, self.w, self.h, theme.colour("border")) end
	if self.title then
		local pad = self:get("padding") or 0
		ui.draw.text(ctx.el, theme.fonts.body, self.title, x + pad + 1, y + pad + 1, theme.colour("text_dim"))
	end
	local inner = { win = ctx.win, el = ctx.el, ox = x, oy = y }
	for _, child in ipairs(self.children) do ui.draw_widget(inner, child) end
end

function Container:hit(ctx, px, py)
	local ax, ay = ctx.ox + self.x, ctx.oy + self.y
	if px < ax or px >= ax + self.w or py < ay or py >= ay + self.h then return nil end
	local inner = { win = ctx.win, el = ctx.el, ox = ax, oy = ay }
	for i = #self.children, 1, -1 do
		local child = self.children[i]
		if child:get("visible") ~= false then
			local found, fx, fy = child:hit(inner, px, py)
			if found then return found, fx, fy end
		end
	end
	return self, ax, ay
end

function Container:wheel(ctx, px, py, del)
	local ax, ay = ctx.ox + self.x, ctx.oy + self.y
	local inner = { win = ctx.win, el = ctx.el, ox = ax, oy = ay }
	for i = #self.children, 1, -1 do
		local child = self.children[i]
		if child:get("visible") ~= false and child:wheel(inner, px, py, del) then return true end
	end
	return false
end

local Column = ui.class(Container)
local Row = ui.class(Container)
local Panel = ui.class(Container)

--- A container that stacks its children from top to bottom.
function ui.column(fields) return Container.make(Column, "column", fields) end

--- A container that puts its children in a line from left to right.
function ui.row(fields) return Container.make(Row, "row", fields) end

--- A column with an optional frame (`border`) and `title`, and a padding of the theme's by default.
function ui.panel(fields)
	fields = fields or {}
	if fields.padding == nil then fields.padding = function() return ui.theme.metrics.padding end end
	return Container.make(Panel, "column", fields)
end
