-- context: menu
-- Rules I14, I15: move and move-outside routing, deltas, OnMouseMove every frame, consumption by the front element, nested children.
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
local LOG = {}
local function mk(x, y, w, h, name, consume)
	local p = ISPanel:new(x, y, w, h); p:initialise(); p:instantiate()
	p.onMouseMove = function(self, dx, dy) LOG[#LOG + 1] = name .. ".move(" .. dx .. "," .. dy .. ")" end
	p.onMouseMoveOutside = function(self, dx, dy) LOG[#LOG + 1] = name .. ".outside(" .. dx .. "," .. dy .. ")" end
	p.javaObject:setConsumeMouseEvents(consume)
	return p
end
local back = mk(100, 100, 300, 300, "BACK", true)
local kid = mk(20, 20, 100, 100, "KID", true)
local hiddenKid = mk(150, 20, 50, 50, "HIDDEN", true)
hiddenKid.javaObject:setVisible(false)
back:addChild(kid); back:addChild(hiddenKid)
local front = mk(300, 200, 200, 200, "FRONT", true)
local passive = mk(550, 100, 100, 100, "PASSIVE", false)
back:addToUIManager(); front:addToUIManager(); passive:addToUIManager()
local worldMoves = 0
local function onMove() worldMoves = worldMoves + 1 end
Events.OnMouseMove.Add(onMove)
P.wait(3)
moveTo(700, 600)
for _, c in ipairs({ { "to_kid", 150, 150 }, { "to_back_only", 350, 150 }, { "to_front_and_back_overlap", 350, 250 }, { "to_front_only", 480, 380 }, { "to_passive", 600, 150 }, { "to_nowhere", 700, 600 } }) do
	LOG = {}; worldMoves = 0
	moveTo(c[2], c[3])
	P.emit(c[1], { calls = LOG, onMouseMoveEvents = worldMoves })
end
LOG = {}; worldMoves = 0
moveTo(700, 600)
for i = 1, 10 do P.wait(1) end
P.emit("stationary_nowhere_10_frames", { calls = LOG, onMouseMoveEvents = worldMoves })
moveTo(350, 250); LOG = {}; worldMoves = 0
for i = 1, 10 do P.wait(1) end
P.emit("stationary_over_consumers_10_frames", { calls = LOG, onMouseMoveEvents = worldMoves, lastX = UIManager.getLastMouseX(), lastY = UIManager.getLastMouseY() })
Events.OnMouseMove.Remove(onMove)
back:removeFromUIManager(); front:removeFromUIManager(); passive:removeFromUIManager()
P.wait(2)
