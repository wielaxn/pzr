-- context: menu
-- Rules I2b, I16: wheel dispatch, del sign, OnMouseWheel value, consumption through parents, occlusion.
-- Uses P.wheel(dir) with dir 1 and -1; which direction is "up" is reported by the sign of the emitted OnMouseWheel value.
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
local LOG = {}
local function mk(x, y, w, h, name, ret, consume)
	local p = ISPanel:new(x, y, w, h); p:initialise(); p:instantiate()
	p.onMouseWheel = function(self, del) LOG[#LOG + 1] = name .. ".wheel(" .. tostring(del) .. ")"; return ret end
	p.javaObject:setConsumeMouseEvents(consume)
	return p
end
local back = mk(100, 100, 300, 300, "BACK", true, true)
local kid = mk(20, 20, 100, 100, "KID", true, true)
back:addChild(kid)
local passiveParent = mk(500, 100, 200, 200, "PARENT_NOT_CONSUMING", true, false)
local passiveKid = mk(10, 10, 50, 50, "KID_OF_PASSIVE", true, true)
passiveParent:addChild(passiveKid)
local front = mk(250, 250, 100, 100, "FRONT", nil, true)   -- covers part of BACK, returns nil
back:addToUIManager(); passiveParent:addToUIManager(); front:addToUIManager()
local ev = {}
local function onWheel(v) ev[#ev + 1] = "OnMouseWheel(" .. tostring(v) .. ")" end
Events.OnMouseWheel.Add(onWheel)
P.wait(3)
for _, c in ipairs({ { "kid", 150, 150 }, { "back_only", 380, 150 }, { "front_over_back", 300, 300 }, { "kid_of_non_consuming_parent", 530, 130 }, { "nowhere", 700, 600 } }) do
	moveTo(c[2], c[3])
	for _, b in ipairs({ { "dir_1", 1 }, { "dir_m1", -1 } }) do
		LOG = {}; ev = {}
		P.wheel(b[2]); P.wait(3)
		P.emit(c[1] .. "_" .. b[1], { calls = LOG, events = ev })
	end
end
Events.OnMouseWheel.Remove(onWheel)
back:removeFromUIManager(); passiveParent:removeFromUIManager(); front:removeFromUIManager()
P.wait(2)
