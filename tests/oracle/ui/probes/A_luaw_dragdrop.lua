-- context: world
-- Lua-owned (V15), best effort: start an inventory drag with the real pointer, move out of the pane, release outside; record ISMouseDrag state and engine routing.
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
P.wait(40)
local page = getPlayerInventory(0)
if page == nil then P.emit("no_inventory_page", { n = 0 }) else
	page:setVisible(true); page:addToUIManager(); P.wait(5)
	local pane = page.inventoryPane
	local px, py = pane:getAbsoluteX(), pane:getAbsoluteY()
	P.emit("diag", { paneVisible = tostring(pane:isReallyVisible()), pageVisible = tostring(page:isReallyVisible()), collapsed = tostring(page.isCollapsed), pageX = page:getAbsoluteX(), pageY = page:getAbsoluteY(), pageW = page:getWidth(), pageH = page:getHeight(), scrollH = pane:getScrollHeight() })
	P.emit("pane", { x = px, y = py, w = pane:getWidth(), h = pane:getHeight(), itemHgt = pane.itemHgt, items = #pane.itemslist })
	if #pane.itemslist > 0 then
		local rowY = nil
		for yy = py + 5, py + pane:getHeight() - 5, 4 do          -- find a row with the pane's own hover index
			moveTo(px + 60, yy)
			pane:onMouseMove(0, 0)    -- let the pane re-read the pointer itself
			if pane.mouseOverOption ~= nil and pane.mouseOverOption > 0 then rowY = yy; break end
		end
		P.emit("row_found", { rowY = rowY or -1, mouseOverOption = pane.mouseOverOption })
		if rowY then
			P.mousedown(1); P.wait(3)
			P.emit("after_press", { dragging = tostring(ISMouseDrag.dragging ~= nil), focusIsPane = tostring(ISMouseDrag.draggingFocus == pane) })
			moveTo(px + 60, rowY + 40); moveTo(700, 400)
			P.emit("while_moved_outside", { dragging = tostring(ISMouseDrag.dragging ~= nil), buttonDown = isMouseButtonDown(0), dragStarted = tostring(pane.dragStarted) })
			P.mouseup(1); P.wait(4)
			P.emit("after_release_outside", { dragging = tostring(ISMouseDrag.dragging ~= nil) })
		end
	end
	page:removeFromUIManager()
end
