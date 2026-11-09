-- context: menu
-- Rules T32, I17: isMouseOver / isPointOver with occlusion by root elements and by siblings that do or do not consume mouse events; isForceCursorVisible.
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
local function mk(x, y, w, h, consume)
	local p = ISPanel:new(x, y, w, h); p:initialise(); p:instantiate(); p.javaObject:setConsumeMouseEvents(consume); return p
end
local back = mk(100, 100, 300, 300, true)
local k1 = mk(20, 20, 100, 100, true)
local k2 = mk(60, 60, 100, 100, true)      -- sibling above k1, consuming
local k3 = mk(100, 20, 100, 100, false)    -- sibling above k2, not consuming
back:addChild(k1); back:addChild(k2); back:addChild(k3)
local front = mk(250, 250, 200, 200, false)   -- root above back, not consuming
back:addToUIManager(); front:addToUIManager()
P.wait(3)
local function snap(tag)
	P.emit(tag, { back = back.javaObject:isMouseOver(), k1 = k1.javaObject:isMouseOver(), k2 = k2.javaObject:isMouseOver(), k3 = k3.javaObject:isMouseOver(),
		front = front.javaObject:isMouseOver(), forceCursor = UIManager.isForceCursorVisible() })
end
moveTo(130, 130); snap("k1_k2_overlap")
moveTo(125, 125); snap("k1_only_pixel_edge")
moveTo(215, 140); snap("k3_over_k2")
moveTo(170, 170); snap("k1_k2_overlap_consuming_sibling")
moveTo(300, 120); snap("k3_only")
moveTo(300, 300); snap("back_front_overlap")
moveTo(600, 600); snap("nowhere")
front.javaObject:setForceCursorVisible(true); moveTo(600, 600); snap("force_cursor_on_front_pointer_away")
front.javaObject:setForceCursorVisible(false)
back.javaObject:setMaxDrawHeight(150); moveTo(130, 300); snap("below_draw_height_cap")
back:removeFromUIManager(); front:removeFromUIManager()
P.wait(2)
