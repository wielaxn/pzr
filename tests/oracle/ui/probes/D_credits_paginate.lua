-- context: menu
-- The credits screen opened from the menu: the order of the text, resize and pagination steps of its text panel.
local rows = {}
local function note(tag, value) rows[#rows + 1] = "f" .. P.frame() .. " " .. tag .. "=" .. tostring(value) end
local function wrap(table, name, label, show)
	local old = table[name]
	table[name] = function(self, ...)
		note(label .. "_in", show(self))
		local result = old(self, ...)
		note(label .. "_out", show(self))
		return result
	end
	return function() table[name] = old end
end
local function rich(self) return "len=" .. #(self.text or "") .. " sh=" .. self:getScrollHeight() .. " dirty=" .. tostring(self.textDirty) end
local function screen(self) return "rich_len=" .. #(self.richText.text or "") .. " dirty=" .. tostring(self.richText.textDirty) .. " sh=" .. self.richText:getScrollHeight() end
local restore = {
	wrap(ISRichTextPanel, "paginate", "paginate", rich),
	wrap(ISRichTextPanel, "onResize", "rich_on_resize", rich),
	wrap(ISRichTextPanel, "render", "rich_render", rich),
	wrap(CreditsScreen, "setVisible", "screen_set_visible", screen),
	wrap(CreditsScreen, "doCreditsText", "do_credits_text", screen),
	wrap(CreditsScreen, "onResize", "screen_on_resize", screen),
	wrap(CreditsScreen, "create", "screen_create", function() return "" end),
}
P.wait(2)
P.mouse(200, 607)
P.wait(3)
P.click(1)
P.wait(6)
for _, undo in ipairs(restore) do undo() end
P.emit("paginate", { rows = rows })
