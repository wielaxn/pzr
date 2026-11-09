-- context: menu
-- Rules T22, T22b, T23: order of prerender, children, render, root list order, OnPreUIDraw / OnPostUIDraw.
local frame, seq = 0, {}
local function note(s) if frame == 10 then seq[#seq + 1] = s end end
local function mk(x, y, name)
	local p = ISPanel:new(x, y, 80, 60); p:initialise(); p:instantiate()
	p.prerender = function() note(name .. ":pre") end
	p.render = function() note(name .. ":ren") end
	return p
end
local a, a1, a2, b = mk(100, 100, "A"), mk(0, 0, "A1"), mk(0, 0, "A2"), mk(300, 100, "B")
a:addChild(a1); a:addChild(a2)
local function onPre() note("OnPreUIDraw") end
local function onPost() note("OnPostUIDraw") end
Events.OnPreUIDraw.Add(onPre); Events.OnPostUIDraw.Add(onPost)
a:addToUIManager(); b:addToUIManager()
local renders, t0 = 0, getTimestampMs()
local oldRender = b.render
b.render = function() renders = renders + 1; oldRender() end
for i = 1, 180 do P.wait(1); frame = frame + 1 end
local dt = getTimestampMs() - t0
P.emit("order_frame_10", seq)
P.emit("render_rate", { frames = 180, renders = renders, elapsedMs = dt, uiRenderFPS = getCore():getOptionUIRenderFPS(), offscreen = getCore():getOptionUIFBO() })
Events.OnPreUIDraw.Remove(onPre); Events.OnPostUIDraw.Remove(onPost)
a:removeFromUIManager(); b:removeFromUIManager()
P.wait(2)
