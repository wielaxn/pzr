-- context: menu
-- Rule I8: coordinates handed to outside callbacks (parent-local for a parent's children on press, recursive with child coordinates on release), scrolled parent.
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
local LOG = {}
local function mk(x, y, w, h, name)
	local p = ISPanel:new(x, y, w, h); p:initialise(); p:instantiate()
	for _, ev in ipairs({ "onMouseDownOutside", "onMouseUpOutside", "onRightMouseDownOutside", "onRightMouseUpOutside" }) do
		p[ev] = function(self, mx, my) LOG[#LOG + 1] = name .. "." .. ev .. "(" .. tostring(mx) .. "," .. tostring(my) .. ")" end
	end
	return p
end
local par = mk(100, 100, 300, 300, "P"); local a = mk(10, 10, 50, 50, "A"); local b = mk(100, 100, 50, 50, "B"); local ag = mk(5, 5, 10, 10, "AG")
a:addChild(ag); par:addChild(a); par:addChild(b)
local other = mk(500, 100, 100, 100, "OTHER")
par:addToUIManager(); other:addToUIManager()
P.wait(3)
moveTo(350, 350)   -- inside P (100..400) but outside children A (110..160) and B (200..250)
for _, scroll in ipairs({ 0, -20 }) do
	par.javaObject:setScrollChildren(scroll ~= 0)
	par.javaObject:setYScroll(scroll)
	P.wait(2)
	LOG = {}; P.click(1); P.wait(3); P.emit("left_click_in_P_only_scroll" .. scroll, LOG)
	LOG = {}; P.click(3); P.wait(3); P.emit("right_click_in_P_only_scroll" .. scroll, LOG)
end
moveTo(520, 120)   -- inside OTHER: P is outside as a root element
par.javaObject:setScrollChildren(false)
LOG = {}; P.click(1); P.wait(3); P.emit("left_click_in_OTHER", LOG)
par:removeFromUIManager(); other:removeFromUIManager()
P.wait(2)
