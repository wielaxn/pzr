-- pzr engine script (written for this project; not game material)
-- The base of every widget of pzr.ui (spec/ui/debug-framework.md A2): the common fields, the pull rule (a field that holds a value may hold a function
-- that answers it, DF5), the size and hit rules and the empty event handlers. A widget class is made with `ui.class`; a constructor takes one table of
-- fields.

local ui = pzr.ui

local Widget = {}
Widget.__index = Widget
ui.Widget = Widget

--- A new widget class that inherits from `parent` (the base widget when none is given).
function ui.class(parent)
	local class = {}
	class.__index = class
	setmetatable(class, { __index = parent or Widget })
	return class
end

local DEFAULTS = {
	visible = true,
	enabled = true,
	width = "content",
	height = "content",
	weight = 1,
	margin = 0,
	x = 0,
	y = 0,
	w = 0,
	h = 0,
}

--- Gives the table of fields the class and the common defaults.
function Widget.make(class, fields)
	local widget = fields or {}
	for name, value in pairs(DEFAULTS) do
		if widget[name] == nil then widget[name] = value end
	end
	return setmetatable(widget, class)
end

--- The value of a field: a function field is asked (the pull rule).
function Widget:get(name)
	local value = self[name]
	if type(value) == "function" then return value() end
	return value
end

--- Whether the widget and everything above it is enabled.
function Widget:is_enabled()
	if self:get("enabled") == false then return false end
	return not self.parent or self.parent:is_enabled()
end

--- The width and the height the widget wants when nothing says otherwise.
function Widget:content_size() return 0, 0 end

--- Arranges what the widget holds, after its rectangle was set.
function Widget:layout() end

--- Draws the widget; `ctx` holds the window, its root element and the offset of the widget's parent in the window.
function Widget:draw(ctx) end

--- The widget under the point (px, py) of the window, with the window position of its top left corner: the widget itself when the point is inside
--- its rectangle. Containers look into their children first.
function Widget:hit(ctx, px, py)
	local ax, ay = ctx.ox + self.x, ctx.oy + self.y
	if px >= ax and px < ax + self.w and py >= ay and py < ay + self.h then return self, ax, ay end
	return nil
end

--- The empty handlers; a press is given the point inside the widget.
function Widget:on_press(win, lx, ly, button) end
function Widget:on_release(win, lx, ly, button, inside) end
function Widget:on_drag(win, px, py) end

--- A turn of the wheel at a point; true when the widget took it.
function Widget:wheel(ctx, px, py, del) return false end

--- The window the widget is in: the one its topmost ancestor was given as content.
function Widget:window()
	local node = self
	while node.parent do node = node.parent end
	return node.win
end

--- The name the errors of this widget are filed under: its window and its own id.
function Widget:where()
	local win = self:window()
	return (win and win.id or "?") .. "/" .. (self.id or "?")
end

--- Calls the handler of the widget in a protected call.
function Widget:fire(name, ...)
	local handler = self[name]
	if handler then ui.protect(self:where(), handler, ...) end
end

--- Draws a widget in a protected call; one that raises draws as a one-pixel red outline with its id and the window goes on.
function ui.draw_widget(ctx, widget)
	if widget:get("visible") == false then return end
	local ok = ui.protect(widget:where(), widget.draw, widget, ctx)
	if not ok then
		local theme = ui.theme
		local x, y = ctx.ox + widget.x, ctx.oy + widget.y
		ui.draw.border(ctx.el, x, y, math.max(2, widget.w), math.max(2, widget.h), theme.colour("error"))
		ui.draw.text(ctx.el, theme.fonts.body, tostring(widget.id or "?"), x + 2, y + 1, theme.colour("error"))
	end
end
