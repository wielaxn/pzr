-- context: menu
-- Rule I21: key hooks of root elements with want-key-events, consumption through isKeyConsumed, children never asked.
local LOG, frame = {}, 0
local function waitFrames(n) for i = 1, n do P.wait(1); frame = frame + 1 end end
local function mk(x, name, wantKeys, consumeKey)
	local p = ISPanel:new(x, 100, 80, 60); p.wantKeyEvents = wantKeys; p:initialise(); p:instantiate()
	p.onKeyPress = function(self, k) LOG[#LOG + 1] = name .. ".onKeyPress(" .. k .. ")" end
	p.onKeyRepeat = function(self, k) LOG[#LOG + 1] = name .. ".onKeyRepeat(" .. k .. ")" end
	p.onKeyRelease = function(self, k) LOG[#LOG + 1] = name .. ".onKeyRelease(" .. k .. ")" end
	p.isKeyConsumed = function(self, k) return consumeKey ~= nil and k == consumeKey end
	return p
end
local J, K = Keyboard.KEY_J, Keyboard.KEY_K
local back = mk(100, "BACK_wants", true, nil)
local front = mk(300, "FRONT_wants_consumes_J", true, J)
local mute = mk(500, "MUTE_no_want", false, nil)
local kid = mk(10, "CHILD_wants", true, nil); kid:setX(10); kid:setY(10)
front:addChild(kid)
back:addToUIManager(); front:addToUIManager(); mute:addToUIManager()
local function ev(n) return function(k) LOG[#LOG + 1] = "event:" .. n .. "(" .. k .. ")" end end
local hs = { OnKeyStartPressed = ev("OnKeyStartPressed"), OnKeyPressed = ev("OnKeyPressed"), OnKeyKeepPressed = ev("OnKeyKeepPressed") }
for n, h in pairs(hs) do Events[n].Add(h) end
waitFrames(3)
LOG = {}; P.keydown("j"); waitFrames(4); P.keyup("j"); waitFrames(3)
P.emit("key_J_consumed_by_front", LOG)
LOG = {}; P.keydown("k"); waitFrames(4); P.keyup("k"); waitFrames(3)
P.emit("key_K_not_consumed", LOG)
front.javaObject:setVisible(false)
LOG = {}; P.key("k"); waitFrames(4)
P.emit("key_K_front_hidden", LOG)
for n, h in pairs(hs) do Events[n].Remove(h) end
back:removeFromUIManager(); front:removeFromUIManager(); mute:removeFromUIManager()
waitFrames(2)
