-- pzr engine script (written for this project; not game material)
-- The last file of the library: the entry points that are not a widget.

local ui = pzr.ui

--- The windows of this library in the order they were made.
function ui.all_windows()
	local list = {}
	for _, win in pairs(ui.windows) do list[#list + 1] = win end
	table.sort(list, function(a, b) return a.id < b.id end)
	return list
end

--- Takes every window of the library out of the interface and forgets them (a reload of the library, a test).
function ui.shutdown()
	for _, win in pairs(ui.windows) do
		if win.el then
			win.el:setVisible(false)
			UIManager.RemoveElement(win.el)
		end
	end
	ui.windows = {}
	ui.active_window = nil
end

ui.version = 1
