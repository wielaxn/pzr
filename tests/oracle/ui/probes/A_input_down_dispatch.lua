-- context: menu
-- Rules I3, I5, I6, I7, T30, T31: which element gets a press or release first, local coordinates, edge pixels, outside calls.
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
local LOG = {}
local EVENTS = { "onMouseDown", "onMouseUp", "onMouseDownOutside", "onMouseUpOutside", "onRightMouseDown", "onRightMouseUp", "onRightMouseDownOutside", "onRightMouseUpOutside" }
local function mk(x, y, w, h, name)
	local p = ISPanel:new(x, y, w, h); p:initialise(); p:instantiate()
	p.onFocus = function() end   -- keep the list order fixed (the stock onFocus raises root elements)
	p:setAlwaysOnTop(true)       -- above the menu's own elements, so a click on 'nowhere' cannot reach the menu
	for _, ev in ipairs(EVENTS) do
		p[ev] = function(self, mx, my)
			LOG[#LOG + 1] = name .. "." .. string.gsub(ev, "^on", "") .. "(" .. tostring(mx) .. "," .. tostring(my) .. ")"
			return true
		end
	end
	return p
end
local r1 = mk(100, 100, 200, 200, "R1"); local c1 = mk(20, 20, 100, 100, "C1"); local g = mk(10, 10, 40, 40, "G"); local c2 = mk(150, 150, 30, 30, "C2")
r1:addChild(c1); c1:addChild(g); r1:addChild(c2)
local r2 = mk(250, 150, 200, 200, "R2")
local r3 = mk(500, 100, 100, 100, "R3")
local blocker = ISPanel:new(0, 0, 1280, 720); blocker:initialise(); blocker:instantiate(); blocker.background = false; blocker.onFocus = function() end
blocker:setAlwaysOnTop(true); blocker:addToUIManager()   -- added first: behind the other always-on-top panels, above the menu; swallows clicks that hit nothing
r1:addToUIManager(); r2:addToUIManager(); r3:addToUIManager()   -- list order back to front: R1, R2, R3
P.wait(3)
local cases = {
	{ "in_grandchild", 135, 135 }, { "in_child_only", 200, 200 }, { "in_R1_only", 105, 105 }, { "R1_and_R2_overlap", 260, 200 },
	{ "R2_only", 400, 300 }, { "nowhere", 700, 600 }, { "child_top_left_pixel", 120, 120 }, { "child_first_inner_pixel", 121, 121 },
	{ "root_top_left_pixel", 100, 100 }, { "root_last_pixel", 599, 199 }, { "root_just_outside", 600, 200 }, { "root_just_outside_left", 499, 150 }, { "root_first_pixel_left_edge", 500, 150 },
}
for _, c in ipairs(cases) do
	moveTo(c[2], c[3])
	LOG = {}
	P.click(1); P.wait(3)
	P.emit("left_" .. c[1], LOG)
	LOG = {}
	P.click(3); P.wait(3)
	P.emit("right_" .. c[1], LOG)
end
r1:removeFromUIManager(); r2:removeFromUIManager(); r3:removeFromUIManager(); blocker:removeFromUIManager()
P.wait(2)
