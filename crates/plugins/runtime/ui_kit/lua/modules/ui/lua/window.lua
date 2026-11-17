-- pzr engine script (written for this project; not game material)
-- The window: one root element of the interface tree with a title bar, a close button, drag by the title, resize by the edges and the corner, raise on
-- press, collapse by a double press on the title, and a content container the window lays out, draws and routes the pointer to itself
-- (spec/ui/debug-framework.md DF4, DF8, DF10, DF12, DF15, DF16). The widgets inside are Lua objects, not engine elements.

local ui = pzr.ui
local Window = {}
Window.__index = Window
ui.windows = {}

local DOUBLE_PRESS_MS = 500
local DOUBLE_PRESS_PIXELS = 5
local DEFAULT_PLACE = { x = 40, y = 40, w = 300, h = 200 }
local EDGE_LEFT, EDGE_RIGHT, EDGE_TOP, EDGE_BOTTOM = 1, 2, 4, 8
local created = 0

local function m() return ui.theme.metrics end

local function screen_size()
	local core = getCore()
	return core:getScreenWidth(), core:getScreenHeight()
end

--- A window from the fields `id`, `title`, `x`, `y`, `w`, `h`, `min_w`, `min_h`, `resizable`, `closable`, `open`, `collapsed`, `content`, `on_close`,
--- `on_open`. A window made twice with one `id` is one window: the second call gives back the first (DF8).
function ui.window(fields)
	fields = fields or {}
	created = created + 1
	local id = fields.id or ("window" .. created)
	if ui.windows[id] then return ui.windows[id] end
	local win = setmetatable({
		id = id,
		title = fields.title or id,
		x = fields.x or DEFAULT_PLACE.x,
		y = fields.y or DEFAULT_PLACE.y,
		w = fields.w or DEFAULT_PLACE.w,
		h = fields.h or DEFAULT_PLACE.h,
		min_w = fields.min_w or 0,
		min_h = fields.min_h or 0,
		resizable = fields.resizable ~= false,
		closable = fields.closable ~= false,
		open = fields.open ~= false,
		collapsed = fields.collapsed == true,
		layer = fields.layer or "tool",
		on_close = fields.on_close,
		on_open = fields.on_open,
		hover = nil,
		pressed = nil,
		focus = nil,
		needs_layout = true,
	}, Window)
	ui.windows[id] = win
	ui.layout_file.apply(win)
	win:set_content(fields.content)
	win:create_element()
	return win
end

--- Gives the window its content widget.
function Window:set_content(content)
	self.content = content
	if content then content.win = self end
	self.needs_layout = true
end

function Window:create_element()
	local callbacks = { win = self }
	function callbacks.render(table) table.win:render() end
	function callbacks.update(table) table.win:update() end
	function callbacks.onMouseDown(table, x, y) return table.win:mouse_down(x, y, 0) end
	function callbacks.onMouseUp(table, x, y) return table.win:mouse_up(x, y, 0) end
	function callbacks.onRightMouseDown(table, x, y) return table.win:mouse_down(x, y, 1) end
	function callbacks.onRightMouseUp(table, x, y) return table.win:mouse_up(x, y, 1) end
	function callbacks.onMouseMove(table, dx, dy) return table.win:mouse_move(dx, dy) end
	function callbacks.onMouseWheel(table, del) return table.win:mouse_wheel(del) end
	local element = UIElement.new(callbacks)
	self.el = element
	element:setConsumeMouseEvents(true)
	element:setAlwaysOnTop(true)
	self:sync_element()
	UIManager.AddUI(element)
end

--- The height the element takes: the whole window, or only its title bar when collapsed.
function Window:shown_height()
	if self.collapsed then return m().title_bar + 2 * m().border end
	return self.h
end

function Window:sync_element()
	local element = self.el
	element:setX(self.x)
	element:setY(self.y)
	element:setWidth(self.w)
	element:setHeight(self:shown_height())
	element:setVisible(self.open)
end

--- Opens or closes the window; a closed window does not lay out, draw or read state (DF10).
function Window:set_open(open)
	if self.open == open then return end
	self.open = open
	self:sync_element()
	ui.layout_file.note(self)
	if open then
		self.needs_layout = true
		if self.on_open then ui.protect(self.id .. "/on_open", self.on_open, self) end
	elseif self.on_close then
		ui.protect(self.id .. "/on_close", self.on_close, self)
	end
end

function Window:close() self:set_open(false) end

function Window:set_collapsed(collapsed)
	self.collapsed = collapsed
	self:sync_element()
	ui.layout_file.note(self)
end

--- Moves and sizes the window, keeping it at least its minimum size and its title bar on the screen.
function Window:set_rect(x, y, w, h)
	self.w = math.max(w, self.floor_w or 0, self.min_w)
	self.h = math.max(h, self.floor_h or 0, self.min_h)
	self.x, self.y = ui.layout_file.clamp_position(x, y, self.w)
	self.needs_layout = true
	self:sync_element()
end

--- The rectangle of the content inside the window.
function Window:content_rect()
	local border, bar = m().border, m().title_bar
	return border, bar + border, self.w - 2 * border, self.h - bar - 2 * border
end

--- Measures the content, raises the window's least size to it and lays the content out when something changed (DF9, DF10).
function Window:ensure_layout()
	local content = self.content
	if not content then return end
	ui.layout.measure(content)
	local border, bar = m().border, m().title_bar
	local floor_w, floor_h = content.cw + 2 * border, content.ch + bar + 2 * border
	if floor_w ~= self.floor_w or floor_h ~= self.floor_h then
		self.floor_w, self.floor_h = floor_w, floor_h
		self.needs_layout = true
	end
	if self.w < math.max(floor_w, self.min_w) or self.h < math.max(floor_h, self.min_h) then
		self.w = math.max(self.w, floor_w, self.min_w)
		self.h = math.max(self.h, floor_h, self.min_h)
		self:sync_element()
	end
	if self.needs_layout then
		self.needs_layout = false
		local cx, cy, cw, ch = self:content_rect()
		ui.layout.place(content, cx, cy, cw, ch)
	end
end

local function pointer_local(self)
	return getMouseX() - self.el:getAbsoluteX(), getMouseY() - self.el:getAbsoluteY()
end

function Window:is_active() return ui.active_window == self end

function Window:close_button_rect()
	local bar = m().title_bar
	local size = bar - 6
	return self.w - m().border - size - 3, m().border + 3, size, size
end

local function inside(px, py, x, y, w, h)
	return px >= x and px < x + w and py >= y and py < y + h
end

function Window:draw_frame(ctx)
	local theme, el, metrics = ui.theme, self.el, m()
	local height = self:shown_height()
	ui.draw.fill(el, 0, 0, self.w, height, theme.colour("window_bg"))
	local title_colour = theme.colour(self:is_active() and "title_active" or "title_inactive")
	ui.draw.fill(el, metrics.border, metrics.border, self.w - 2 * metrics.border, metrics.title_bar, title_colour)
	local font = theme.fonts.title
	local room = self.w - 2 * metrics.padding - (self.closable and metrics.title_bar or 0)
	local top = metrics.border + math.floor((metrics.title_bar - ui.text.line_height(font)) / 2)
	ui.draw.text(el, font, ui.text.fit(font, self.title, room), metrics.padding, top, theme.colour("text"))
	if self.closable then
		local x, y, w, h = self:close_button_rect()
		local look = (self.hover == "close") and "button_hover" or "button_rest"
		ui.draw.fill(el, x, y, w, h, theme.colour(look))
		ui.draw.glyph(el, "close", x + 3, y + 3, w - 6, theme.colour("text"))
	end
	ui.draw.border(el, 0, 0, self.w, height, theme.colour("border"))
	if self.resizable and not self.collapsed then
		local grip = metrics.grip
		ui.draw.glyph(el, "right", self.w - grip - 1, self.h - grip - 1, grip, theme.colour("border"))
	end
end

function Window:update_hover()
	self.hover = nil
	if not self.el:isMouseOver() then return end
	local px, py = pointer_local(self)
	if self.closable and inside(px, py, self:close_button_rect()) then
		self.hover = "close"
		return
	end
	if self.collapsed or not self.content then return end
	self.hover = self.content:hit({ win = self, el = self.el, ox = 0, oy = 0 }, px, py)
end

function Window:render()
	if not self.open then return end
	self:ensure_layout()
	self:update_hover()
	local ctx = { win = self, el = self.el, ox = 0, oy = 0 }
	ui.protect(self.id .. "/frame", self.draw_frame, self, ctx)
	if not self.collapsed and self.content then
		ui.draw_widget(ctx, self.content)
	end
end

function Window:update()
	ui.layout_file.tick()
end

--- Which part of the window a point is on: `close`, `title`, an edge or corner of the frame as a set of flags, or `content`.
function Window:zone(px, py)
	if self.closable and inside(px, py, self:close_button_rect()) then return "close" end
	if self.resizable and not self.collapsed then
		local edge, flags = m().edge, 0
		if px < edge then flags = flags + EDGE_LEFT elseif px >= self.w - edge then flags = flags + EDGE_RIGHT end
		if py < edge then flags = flags + EDGE_TOP elseif py >= self.h - edge then flags = flags + EDGE_BOTTOM end
		if flags ~= 0 then return "edge", flags end
	end
	if py < m().title_bar + m().border then return "title" end
	return "content"
end

local function now() return getTimestampMs() end

-- pzr:ext D901 a raised window leaves the root list and joins it again, because the engine keeps the order of always-on-top roots whatever is raised
--- Brings the window in front of the other windows of the library. The engine keeps the order of the always-on-top roots whatever is raised, so the
--- window leaves the root list and joins it again at the end (the list's changes wait for the next update).
function Window:raise()
	if ui.active_window ~= self then
		UIManager.RemoveElement(self.el)
		UIManager.AddUI(self.el)
	end
	ui.active_window = self
end

function Window:begin_drag(kind, flags, px, py)
	self.drag = {
		kind = kind, flags = flags,
		pointer_x = getMouseX(), pointer_y = getMouseY(),
		x = self.x, y = self.y, w = self.w, h = self.h,
	}
	self.el:setCapture(true)
end

function Window:press_title(px, py)
	local last = self.last_title_press
	self.last_title_press = { at = now(), x = px, y = py }
	if last and now() - last.at <= DOUBLE_PRESS_MS
		and math.abs(px - last.x) <= DOUBLE_PRESS_PIXELS and math.abs(py - last.y) <= DOUBLE_PRESS_PIXELS then
		self.last_title_press = nil
		self:set_collapsed(not self.collapsed)
		return
	end
	self:begin_drag("move", 0, px, py)
end

function Window:press_content(px, py, button)
	local ctx = { win = self, el = self.el, ox = 0, oy = 0 }
	local widget, ax, ay = self.content:hit(ctx, px, py)
	self.focus = nil
	if not widget then return end
	self.press_origin = { x = ax, y = ay }
	ui.protect(self.id .. "/" .. (widget.id or "?"), widget.on_press, widget, self, px - ax, py - ay, button)
	if self.pressed then self.el:setCapture(true) end
end

function Window:mouse_down(x, y, button)
	if not self.open then return false end
	self:raise()
	self.press_zone = nil
	if button ~= 0 then return true end
	local zone, flags = self:zone(x, y)
	self.press_zone = zone
	if zone == "close" then
		self.pressed_close = true
		self.el:setCapture(true)
	elseif zone == "edge" then
		self:begin_drag("resize", flags, x, y)
	elseif zone == "title" then
		self:press_title(x, y)
	elseif self.content and not self.collapsed then
		self:press_content(x, y, button)
	end
	return true
end

function Window:mouse_up(x, y, button)
	if button ~= 0 then return true end
	local released = self.drag ~= nil
	if self.drag then
		self.drag = nil
		ui.layout_file.note(self)
	end
	if self.pressed_close then
		self.pressed_close = false
		if self:zone(x, y) == "close" then self:close() end
	end
	local pressed = self.pressed
	if pressed then
		self.pressed = nil
		local origin = self.press_origin or { x = 0, y = 0 }
		local ctx = { win = self, el = self.el, ox = 0, oy = 0 }
		local under = self.content and self.content:hit(ctx, x, y)
		ui.protect(self.id .. "/" .. (pressed.id or "?"), pressed.on_release, pressed, self, x - origin.x, y - origin.y, button, under == pressed)
		released = true
	end
	self.el:setCapture(false)
	return true
end

function Window:apply_drag()
	local drag = self.drag
	local dx, dy = getMouseX() - drag.pointer_x, getMouseY() - drag.pointer_y
	if drag.kind == "move" then
		local x, y = drag.x + dx, drag.y + dy
		local screen_w, screen_h = screen_size()
		local snap = m().snap
		if math.abs(x) <= snap then x = 0 end
		if math.abs(x + self.w - screen_w) <= snap then x = screen_w - self.w end
		if math.abs(y) <= snap then y = 0 end
		if math.abs(y + self.h - screen_h) <= snap then y = screen_h - self.h end
		self:set_rect(x, y, self.w, self.h)
		return
	end
	local x, y, w, h = drag.x, drag.y, drag.w, drag.h
	local flags = drag.flags
	local least_w = math.max(self.floor_w or 0, self.min_w)
	local least_h = math.max(self.floor_h or 0, self.min_h)
	if flags % 2 >= 1 then
		local right = drag.x + drag.w
		w = math.max(least_w, drag.w - dx)
		x = right - w
	end
	if math.floor(flags / EDGE_RIGHT) % 2 == 1 then w = math.max(least_w, drag.w + dx) end
	if math.floor(flags / EDGE_TOP) % 2 == 1 then
		local bottom = drag.y + drag.h
		h = math.max(least_h, drag.h - dy)
		y = bottom - h
	end
	if math.floor(flags / EDGE_BOTTOM) % 2 == 1 then h = math.max(least_h, drag.h + dy) end
	self:set_rect(x, y, w, h)
end

function Window:mouse_move(dx, dy)
	if self.drag then
		self:apply_drag()
	elseif self.pressed then
		self.pressed:on_drag(self, getMouseX() - self.el:getAbsoluteX(), getMouseY() - self.el:getAbsoluteY())
	end
	return true
end

--- A turn of the wheel anywhere over the window is taken: the title bar and the parts that do not scroll included, so the camera never zooms with the
--- pointer over a window of this library (DF15).
function Window:mouse_wheel(del)
	if self.open and not self.collapsed and self.content then
		local px, py = pointer_local(self)
		local ctx = { win = self, el = self.el, ox = 0, oy = 0 }
		ui.protect(self.id .. "/wheel", self.content.wheel, self.content, ctx, px, py, del)
	end
	return true
end
