-- pzr engine script (written for this project; not game material)
-- The label: a text that may be a function (pulled when drawn), in a colour token, one font role (spec/ui/debug-framework.md A2).

local ui = pzr.ui
local Label = ui.class(ui.Widget)

--- A label from `text` (a string, a number or a function that answers one), `colour` (a token, default `text`), `font` (a role, default `body`),
--- `align` (`start`, `center` or `end` inside its width when it is wider than the text).
function ui.label(fields)
	fields = fields or {}
	local label = ui.Widget.make(Label, fields)
	label.text = label.text or ""
	return label
end

function Label:string()
	return tostring(self:get("text") or "")
end

function Label:font()
	return ui.theme.fonts[self.font_role or "body"]
end

function Label:content_size()
	return ui.text.size(self:font(), self:string())
end

function Label:draw(ctx)
	local theme = ui.theme
	local font = self:font()
	local colour = theme.colour(self.colour or "text")
	if not self:is_enabled() then colour = theme.colour("text_dim") end
	local string = self:string()
	local x, y = ctx.ox + self.x, ctx.oy + self.y
	local width = ui.text.width(font, string)
	if self.text_align == "center" then
		x = x + math.floor((self.w - width) / 2)
	elseif self.text_align == "end" then
		x = x + self.w - width
	end
	ui.draw.text(ctx.el, font, string, x, y, colour)
end
