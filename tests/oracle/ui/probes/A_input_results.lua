-- context: menu
-- Rule I9: how the result of a boolean callback is read (true, false, nil, number, string) for press, release, right press, wheel.
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
local got = {}
local back = ISPanel:new(100, 100, 200, 200); back:initialise(); back:instantiate()
for _, ev in ipairs({ "onMouseDown", "onMouseUp", "onRightMouseDown", "onRightMouseUp", "onMouseWheel" }) do
	back[ev] = function() got[ev] = true; return true end
end
local front = ISPanel:new(150, 150, 100, 100); front:initialise(); front:instantiate()
back:addToUIManager(); front:addToUIManager()
local ret
local function install(consume)
	for _, ev in ipairs({ "onMouseDown", "onMouseUp", "onRightMouseDown", "onRightMouseUp", "onMouseWheel" }) do front[ev] = function() return ret end end
	front.javaObject:setConsumeMouseEvents(consume)
end
P.wait(3)
moveTo(200, 200)
local worldEv = {}
local function d() worldEv[#worldEv + 1] = "OnMouseDown" end
local function u() worldEv[#worldEv + 1] = "OnMouseUp" end
local function w() worldEv[#worldEv + 1] = "OnMouseWheel" end
Events.OnMouseDown.Add(d); Events.OnMouseUp.Add(u); Events.OnMouseWheel.Add(w)
local variants = { { "true", true }, { "false", false }, { "nil", nil }, { "number1", 1 }, { "string", "yes" } }
for _, consume in ipairs({ true, false }) do
	for _, v in ipairs(variants) do
		ret = v[2]; install(consume); got = {}; worldEv = {}
		P.click(1); P.wait(3); P.click(3); P.wait(3); P.wheel(-1); P.wait(3)
		local seen = {}
		for k, _ in pairs(got) do seen[#seen + 1] = k end
		table.sort(seen)
		P.emit("front_returns_" .. v[1] .. "_consume_" .. tostring(consume), { behindReceived = seen, worldEvents = worldEv })
	end
end
Events.OnMouseDown.Remove(d); Events.OnMouseUp.Remove(u); Events.OnMouseWheel.Remove(w)
back:removeFromUIManager(); front:removeFromUIManager()
P.wait(2)
