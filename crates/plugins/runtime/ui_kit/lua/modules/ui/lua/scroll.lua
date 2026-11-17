-- pzr engine script (written for this project; not game material)
-- The scroll area: a viewport over a larger content with a vertical and a horizontal bar, the wheel, a draggable handle and `follow_end` (stay at the
-- bottom while the content grows, for logs). The clip is the viewport (spec/ui/debug-framework.md A2, DF15).

local ui = pzr.ui
local Scroll = ui.class(ui.Widget)

--- A scroll area over `content` (one widget).
function ui.scroll(fields)
	local scroll = ui.Widget.make(Scroll, fields)
	scroll.scroll_x = scroll.scroll_x or 0
	scroll.scroll_y = scroll.scroll_y or 0
	if scroll.content then scroll.content.parent = scroll end
	return scroll
end

local function clamp(value, low, high)
	if value < low then return low end
	if value > high then return high end
	return value
end

--- A scroll area asks for little: it takes the space its parent gives it and scrolls the rest.
function Scroll:content_size()
	local u = ui.theme.metrics.u
	return self.min_width or 4 * u, self.min_height or 4 * u
end

--- Works out the viewport and the bars for the rectangle the area was given, and places the content at its natural size.
function Scroll:layout()
	local content = self.content
	if not content then
		self.view_w, self.view_h, self.range_x, self.range_y = self.w, self.h, 0, 0
		return
	end
	local bar = ui.theme.metrics.scrollbar
	ui.layout.measure(content)
	local natural_w, natural_h = ui.layout.preferred(content, "w"), ui.layout.preferred(content, "h")
	local view_w, view_h = self.w, self.h
	local vertical = natural_h > view_h
	if vertical then view_w = view_w - bar end
	local horizontal = natural_w > view_w and content.width ~= "fill"
	if horizontal then
		view_h = view_h - bar
		if not vertical and natural_h > view_h then
			vertical = true
			view_w = view_w - bar
		end
	end
	local width = (content.width == "fill" or natural_w < view_w) and view_w or natural_w
	local height = natural_h
	self.view_w, self.view_h = view_w, view_h
	self.vertical, self.horizontal = vertical, horizontal
	local was_at_end = self.follow_end and self.range_y and self.scroll_y >= self.range_y
	self.range_x = math.max(0, width - view_w)
	self.range_y = math.max(0, height - view_h)
	if was_at_end then self.scroll_y = self.range_y end
	self.scroll_x = clamp(self.scroll_x, 0, self.range_x)
	self.scroll_y = clamp(self.scroll_y, 0, self.range_y)
	ui.layout.place(content, 0, 0, width, height)
end

local function inner_context(self, ctx)
	local ax, ay = ctx.ox + self.x, ctx.oy + self.y
	return { win = ctx.win, el = ctx.el, ox = ax - self.scroll_x, oy = ay - self.scroll_y }, ax, ay
end

--- The rectangle of the handle of the vertical bar, relative to the area: x, y, width, height.
function Scroll:handle_rect()
	local bar = ui.theme.metrics.scrollbar
	local content_h = self.range_y + self.view_h
	local length = math.max(ui.theme.metrics.handle_min, math.floor(self.view_h * self.view_h / math.max(1, content_h)))
	length = math.min(length, self.view_h)
	local travel = self.view_h - length
	local top = (self.range_y > 0) and math.floor(travel * self.scroll_y / self.range_y) or 0
	return self.view_w, top, bar, length
end

function Scroll:draw(ctx)
	local theme = ui.theme
	local inner, ax, ay = inner_context(self, ctx)
	self.last_ax, self.last_ay = ax, ay
	if self.content then
		ui.draw.with_clip(ctx.el, ax, ay, self.view_w, self.view_h, function()
			ui.draw_widget(inner, self.content)
		end)
	end
	if self.vertical then
		local bar = theme.metrics.scrollbar
		ui.draw.fill(ctx.el, ax + self.view_w, ay, bar, self.view_h, theme.colour("field_bg"))
		local hx, hy, hw, hh = self:handle_rect()
		local active = self.dragging and "accent" or "button_hover"
		ui.draw.fill(ctx.el, ax + hx + 1, ay + hy, hw - 2, hh, theme.colour(active))
	end
	if self.horizontal then
		local bar = theme.metrics.scrollbar
		ui.draw.fill(ctx.el, ax, ay + self.view_h, self.view_w, bar, theme.colour("field_bg"))
		local length = math.max(theme.metrics.handle_min, math.floor(self.view_w * self.view_w / (self.range_x + self.view_w)))
		local travel = self.view_w - length
		local left = (self.range_x > 0) and math.floor(travel * self.scroll_x / self.range_x) or 0
		ui.draw.fill(ctx.el, ax + left, ay + self.view_h + 1, length, bar - 2, theme.colour("button_hover"))
	end
end

function Scroll:hit(ctx, px, py)
	local inner, ax, ay = inner_context(self, ctx)
	if px < ax or px >= ax + self.w or py < ay or py >= ay + self.h then return nil end
	if self.content and px < ax + self.view_w and py < ay + self.view_h then
		local found, fx, fy = self.content:hit(inner, px, py)
		if found then return found, fx, fy end
	end
	return self, ax, ay
end

function Scroll:on_press(win, lx, ly, button)
	if button ~= 0 or not self.vertical or lx < self.view_w then return end
	local _, hy, _, hh = self:handle_rect()
	win.pressed = self
	if ly >= hy and ly < hy + hh then
		self.dragging = true
		self.grab = ly - hy
	else
		local page = math.max(1, self.view_h - ui.theme.metrics.u)
		self:scroll_by((ly < hy) and -page or page)
	end
end

function Scroll:on_release(win, lx, ly, button, inside)
	self.dragging = false
end

function Scroll:on_drag(win, px, py)
	if not self.dragging then return end
	local _, _, _, length = self:handle_rect()
	local travel = self.view_h - length
	if travel <= 0 then return end
	local top = clamp(py - self.last_ay - self.grab, 0, travel)
	self.scroll_y = math.floor(self.range_y * top / travel)
end

--- Moves the content by whole pixels, kept inside its range.
function Scroll:scroll_by(pixels)
	self.scroll_y = clamp(self.scroll_y + pixels, 0, self.range_y or 0)
end

function Scroll:wheel(ctx, px, py, del)
	local inner, ax, ay = inner_context(self, ctx)
	if px < ax or px >= ax + self.w or py < ay or py >= ay + self.h then return false end
	if self.content and px < ax + self.view_w and py < ay + self.view_h and self.content:wheel(inner, px, py, del) then
		return true
	end
	-- the notch is taken even at the end of the range: it does not pass to an outer area (DF15)
	self:scroll_by(del * 3 * ui.theme.metrics.u)
	return true
end
