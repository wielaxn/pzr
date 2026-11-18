-- pzr engine script (written for this project; not game material)
-- The push button: a text or a drawn glyph, a toggle form, the hover, down and disabled looks (spec/ui/debug-framework.md A2, DF12). A press that
-- leaves the button before the release does not click.

local ui = pzr.ui
local Button = ui.class(ui.Widget)

--- A button from `text` or `glyph`, `toggle` (then `value` is the state), `on_click`.
function ui.button(fields)
	return ui.Widget.make(Button, fields)
end

function Button:string()
	return tostring(self:get("text") or "")
end

function Button:content_size()
	local theme = ui.theme
	local pad = theme.metrics.padding
	if self.glyph then
		local box = theme.metrics.u
		return box + 2 * pad, theme.metrics.row_height
	end
	local width = ui.text.width(theme.fonts.body, self:string())
	return width + 2 * pad, theme.metrics.row_height
end

function Button:is_down(win)
	return win and win.pressed == self and win.hover == self
end

function Button:draw(ctx)
	local theme, win = ui.theme, ctx.win
	local x, y = ctx.ox + self.x, ctx.oy + self.y
	local look = "button_rest"
	if not self:is_enabled() then
		look = "button_disabled"
	elseif self:is_down(win) then
		look = "button_down"
	elseif win.hover == self then
		look = "button_hover"
	elseif self.toggle and self:get("value") then
		look = "selected_row"
	end
	ui.draw.fill(ctx.el, x, y, self.w, self.h, theme.colour(look))
	ui.draw.border(ctx.el, x, y, self.w, self.h, theme.colour((win.focus == self) and "accent" or "border"))
	local colour = theme.colour(self:is_enabled() and "text" or "text_dim")
	if self.glyph then
		local box = theme.metrics.u
		ui.draw.glyph(ctx.el, self.glyph, x + math.floor((self.w - box) / 2), y + math.floor((self.h - box) / 2), box, colour)
		return
	end
	local font = theme.fonts.body
	local string = ui.text.fit(font, self:string(), self.w - 2)
	local top = y + math.floor((self.h - ui.text.line_height(font)) / 2)
	ui.draw.text_centre(ctx.el, font, string, x + math.floor(self.w / 2), top, colour)
end

function Button:on_press(win, lx, ly, button)
	if button ~= 0 or not self:is_enabled() then return end
	win.pressed = self
	win.focus = self
end

function Button:on_release(win, lx, ly, button, inside)
	if button ~= 0 or not inside or not self:is_enabled() then return end
	if self.toggle then self.value = not self:get("value") end
	self:fire("on_click", self)
end
