-- context: menu
-- Rules I4, I13, I20, W19: capture: receives presses/moves outside, counts for isModalVisible, order against front elements, engine modal slot.
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
local LOG = {}
local function mk(x, y, w, h, name, ret)
	local p = ISPanel:new(x, y, w, h); p:initialise(); p:instantiate()
	for _, ev in ipairs({ "onMouseDown", "onMouseUp", "onMouseMove", "onMouseMoveOutside", "onMouseDownOutside", "onMouseUpOutside" }) do
		p[ev] = function(self, a, b) LOG[#LOG + 1] = name .. "." .. ev .. "(" .. tostring(a) .. "," .. tostring(b) .. ")"; return ret end
	end
	return p
end
local cap = mk(500, 100, 100, 100, "CAP", true)
local front = mk(100, 100, 200, 200, "FRONT", true)
cap:addToUIManager(); front:addToUIManager()    -- CAP is behind FRONT in list order
P.wait(3)
P.emit("modal_before", { isModalVisible = UIManager.isModalVisible(), getModal = tostring(UIManager.getModal()) })
cap.javaObject:setCapture(true)
P.emit("modal_after_capture", { isModalVisible = UIManager.isModalVisible(), isCapture = cap.javaObject:isCapture() })
moveTo(150, 150); LOG = {}; P.click(1); P.wait(3)
P.emit("press_on_front_consuming", LOG)
front.onMouseDown = function(self, a, b) LOG[#LOG + 1] = "FRONT.onMouseDown(" .. a .. "," .. b .. ")"; return false end
front.javaObject:setConsumeMouseEvents(false)
LOG = {}; P.click(1); P.wait(3)
P.emit("press_on_front_not_consuming", LOG)
moveTo(700, 500); LOG = {}; P.click(1); P.wait(3)
P.emit("press_in_nowhere", LOG)
LOG = {}; moveTo(710, 520)
P.emit("move_in_nowhere", LOG)
cap.javaObject:setVisible(false)
P.emit("modal_hidden_capture", { isModalVisible = UIManager.isModalVisible() })
cap.javaObject:setVisible(true); cap.javaObject:setCapture(false)
cap:removeFromUIManager(); front:removeFromUIManager()
P.wait(2)
