-- context: menu
-- Rule I10: buttons 2 and above: key events on press / hold, onMouseButtonDown(button) on elements with want-extra-mouse-events.
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
local LOG = {}
local par = ISPanel:new(100, 100, 200, 200); par.wantExtraMouseEvents = true; par:initialise(); par:instantiate()
local kid = ISPanel:new(20, 20, 50, 50); kid.wantExtraMouseEvents = true; kid:initialise(); kid:instantiate()
par.onMouseButtonDown = function(self, b) LOG[#LOG + 1] = "P.onMouseButtonDown(" .. tostring(b) .. ")" end
kid.onMouseButtonDown = function(self, b) LOG[#LOG + 1] = "K.onMouseButtonDown(" .. tostring(b) .. ")" end
par:addChild(kid); par:addToUIManager()
local function ks(k) LOG[#LOG + 1] = "OnKeyStartPressed(" .. k .. ")" end
local function kp(k) LOG[#LOG + 1] = "OnKeyPressed(" .. k .. ")" end
local function kk(k) LOG[#LOG + 1] = "OnKeyKeepPressed(" .. k .. ")" end
Events.OnKeyStartPressed.Add(ks); Events.OnKeyPressed.Add(kp); Events.OnKeyKeepPressed.Add(kk)
P.wait(3)
for _, c in ipairs({ { "middle_on_child", 30 + 100, 30 + 100 }, { "middle_on_parent_only", 250, 250 }, { "middle_outside", 600, 500 } }) do
	moveTo(c[2], c[3]); LOG = {}
	P.mousedown(2); P.wait(4); P.mouseup(2); P.wait(2)
	P.emit(c[1], LOG)
end
Events.OnKeyStartPressed.Remove(ks); Events.OnKeyPressed.Remove(kp); Events.OnKeyKeepPressed.Remove(kk)
par:removeFromUIManager()
P.wait(2)
