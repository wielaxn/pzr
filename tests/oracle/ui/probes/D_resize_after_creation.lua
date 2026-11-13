-- context: menu
-- Whether an element made by the shipped classes (new, initialise, instantiate, then added to the interface) gets its Lua onResize on the next update, by class.
local counts = {}
local function watch(class, label)
	local old = class.onResize
	class.onResize = function(self, ...)
		counts[label] = (counts[label] or 0) + 1
		return old(self, ...)
	end
	return function() class.onResize = old end
end
local restore = { watch(ISPanel, "panel"), watch(ISRichTextPanel, "rich") }
local function made(class, ...)
	local element = class:new(...)
	element:initialise()
	element:instantiate()
	return element
end
P.wait(2)
local panel = made(ISPanel, 10, 10, 100, 50)
local rich = made(ISRichTextPanel, 10, 100, 200, 100)
for _, element in ipairs({ panel, rich }) do element:addToUIManager() end
P.wait(4)
P.emit("counts", { panel = counts.panel or 0, rich = counts.rich or 0 })
for _, element in ipairs({ panel, rich }) do element:removeFromUIManager() end
for _, undo in ipairs(restore) do undo() end
P.wait(2)
