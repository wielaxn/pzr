-- context: menu
-- Rule I12: double-click timing (500 ms), distance (5 px), own-field requirement, parent handler precedence.
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
local LOG = {}
local function stamp() return getTimestampMs() end
local pan = ISPanel:new(100, 100, 300, 300); pan:initialise(); pan:instantiate()
pan.onMouseDown = function(self, x, y) LOG[#LOG + 1] = "down@" .. stamp() .. "(" .. x .. "," .. y .. ")"; return true end
pan:setOnMouseDoubleClick(pan, function(self, x, y) LOG[#LOG + 1] = "double@" .. stamp() .. "(" .. x .. "," .. y .. ")"; return true end)
pan:addToUIManager()
P.wait(3)
local function pair(tag, gapFrames, dx)
	P.wait(40)   -- reset: more than 500 ms since the previous pair
	moveTo(200, 200); LOG = {}
	P.click(1); P.wait(1)
	P.wait(gapFrames)
	moveTo(200 + dx, 200)
	P.click(1); P.wait(2)
	P.emit(tag, LOG)
end
for _, g in ipairs({ 1, 5, 10, 20, 25, 30, 35, 40 }) do pair("gap_frames_" .. g .. "_dx_0", g, 0) end
for _, dx in ipairs({ 3, 5, 6, 8 }) do pair("gap_5_dx_" .. dx, 5, dx) end
-- handler stored in the class (not an own field): must not count
local C = ISPanel:derive("ProbeDbl")
function C:onMouseDoubleClick(x, y) LOG[#LOG + 1] = "class_double" end
local q = C:new(450, 100, 100, 100); q:initialise(); q:instantiate(); q:addToUIManager()
P.wait(40); moveTo(500, 150); LOG = {}
P.click(1); P.wait(2); P.click(1); P.wait(2)
P.emit("class_level_handler", LOG)
-- parent with own handler, child with own handler: which one gets the second press
local par = ISPanel:new(100, 450, 200, 100); par:initialise(); par:instantiate()
local kid = ISPanel:new(10, 10, 50, 50); kid:initialise(); kid:instantiate()
par:setOnMouseDoubleClick(par, function() LOG[#LOG + 1] = "parent_double" end)
kid:setOnMouseDoubleClick(kid, function() LOG[#LOG + 1] = "child_double" end)
par.onMouseDown = function() LOG[#LOG + 1] = "parent_down"; return true end
kid.onMouseDown = function() LOG[#LOG + 1] = "child_down"; return true end
par:addChild(kid); par:addToUIManager()
P.wait(40); moveTo(120, 470); LOG = {}
P.click(1); P.wait(2); P.click(1); P.wait(2)
P.emit("parent_and_child_handlers", LOG)
par:removeFromUIManager(); q:removeFromUIManager(); pan:removeFromUIManager()
P.wait(2)
