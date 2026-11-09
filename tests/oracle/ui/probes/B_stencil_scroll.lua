-- context: menu
-- Scroll offsets do not clip; max draw height skips children by y; renderClippedChildren; an unpaired clip does not leak into the next frame.
-- Spec: drawing D30 D31.
local missing = {}
local function call(o, name, ...)
	local f = o[name]
	if f == nil and o.javaObject then f = o.javaObject[name]; if f then local ok, e = pcall(f, o.javaObject, ...) if not ok then missing[#missing + 1] = name .. ":" .. tostring(e) end return end end
	if f == nil then missing[#missing + 1] = name return end
	local ok, e = pcall(f, o, ...)
	if not ok then missing[#missing + 1] = name .. ":" .. tostring(e) end
end
local panel = ISPanel:new(0, 0, getCore():getScreenWidth(), getCore():getScreenHeight())
panel.backgroundColor = {r = 0.1, g = 0.1, b = 0.1, a = 1}
panel.borderColor = {r = 0, g = 0, b = 0, a = 0}
panel:initialise() panel:instantiate()  -- before any child is added: children added to an uninstantiated panel are not attached to the engine element
local function box(parent, x, y, w, h, r, g, b)
	local p = ISPanel:new(x, y, w, h)
	p.backgroundColor = {r = r, g = g, b = b, a = 1}
	p.borderColor = {r = 0, g = 0, b = 0, a = 0}
	p:initialise() p:instantiate()
	parent:addChild(p)
	return p
end
-- 1. parent 100x60 at (20,20); children at y 0, 30, 70 (outside), 90; max draw height 50: children with y >= 50 are not rendered
local par = box(panel, 20, 20, 100, 60, 0.3, 0.3, 0.3)
box(par, 5, 0, 20, 20, 1, 0, 0)
box(par, 30, 30, 20, 20, 0, 1, 0)
box(par, 55, 70, 20, 20, 0, 0, 1)   -- outside the parent rectangle (below), y >= max draw height
call(par, 'setMaxDrawHeight', 50)
-- 2. a child outside its parent with renderClippedChildren default (true) and with false
local p2 = box(panel, 200, 20, 100, 60, 0.3, 0.3, 0.3)
box(p2, 5, 70, 20, 20, 1, 1, 0)     -- entirely below the parent
box(p2, 40, -30, 20, 20, 0, 1, 1)   -- entirely above
box(p2, 70, 40, 60, 20, 1, 0, 1)    -- sticks out at the right
local p3 = box(panel, 400, 20, 100, 60, 0.3, 0.3, 0.3)
call(p3, 'setRenderClippedChildren', false)
box(p3, 5, 70, 20, 20, 1, 1, 0)
box(p3, 40, -30, 20, 20, 0, 1, 1)
box(p3, 70, 40, 60, 20, 1, 0, 1)
-- 3. scroll offsets: a scrolling parent shows children displaced, no clipping
local p4 = box(panel, 20, 200, 120, 80, 0.3, 0.3, 0.3)
call(p4, 'setScrollChildren', true)
local k = box(p4, 10, 10, 30, 30, 1, 0.5, 0)
pcall(function() p4.javaObject:setScrollChildren(true) p4.javaObject:setYScroll(-20) p4.javaObject:setXScroll(-10) end)
P.emit("p4_scroll", {x = p4.javaObject:getXScroll(), y = p4.javaObject:getYScroll()})
panel:addToUIManager()
P.wait(4)
P.emit("missing_calls", {list = missing})
P.shot("stencil_scroll_a")
panel:removeFromUIManager()
