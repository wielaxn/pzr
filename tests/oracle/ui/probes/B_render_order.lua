-- context: menu
-- Order of stages and elements: root list order, always-on-top, bring-to-top, back-most, child order, prerender/render, OnPreUIDraw/OnPostUIDraw, OnRenderTick,
-- draws from a tick event. Spec: render-stage G1 G7 G8 G9, drawing D39 D41.
local W, H = getCore():getScreenWidth(), getCore():getScreenHeight()
local function mk(x, y, w, h, r, g, b, name)
	local p = ISPanel:new(x, y, w, h)
	p.backgroundColor = {r = r, g = g, b = b, a = 1}
	p.borderColor = {r = 1, g = 1, b = 1, a = 1}
	p.name = name
	p:initialise() p:instantiate()
	return p
end
local bg = mk(0, 0, W, H, 0.2, 0.2, 0.2, "bg")
bg:addToUIManager()
-- three overlapping roots added in order A, B, C (C on top)
local A = mk(20, 20, 100, 100, 1, 0, 0, "A") A:addToUIManager()
local B = mk(60, 60, 100, 100, 0, 1, 0, "B") B:addToUIManager()
local C = mk(100, 100, 100, 100, 0, 0, 1, "C") C:addToUIManager()
-- always on top and back most
local top = mk(30, 30, 40, 40, 1, 1, 0, "top") top:addToUIManager() top:setAlwaysOnTop(true)
local back = mk(140, 20, 100, 100, 1, 0, 1, "back") back:addToUIManager() back:backMost()
-- child order and prerender / render
local par = mk(300, 20, 120, 120, 0.4, 0.4, 0.4, "parent")
function par:prerender() self:drawRect(0, 0, 120, 120, 1, 0.6, 0.1, 0.1) end
function par:render() self:drawRect(50, 50, 20, 20, 1, 1, 1, 1) end
local c1 = mk(10, 10, 60, 60, 0, 0.6, 0.6, "c1") c1.backgroundColor = {r = 0, g = 0.6, b = 0.6, a = 1}
local c2 = mk(40, 40, 60, 60, 0.6, 0.6, 0, "c2")
par:addChild(c1) par:addChild(c2)
par:addToUIManager()
-- event draws
local function box(x, y, r, g, b) getRenderer():renderRect(x, y, 30, 30, r, g, b, 1) end
local seen = {pre = 0, post = 0, tick = 0, rt = 0}
local function pre() seen.pre = seen.pre + 1 box(20, 300, 1, 0, 0) end
local function post() seen.post = seen.post + 1 box(40, 300, 0, 1, 0) end
local function tick() seen.tick = seen.tick + 1 box(60, 300, 0, 0, 1) end
local function rt() seen.rt = seen.rt + 1 box(80, 300, 1, 1, 0) end
Events.OnPreUIDraw.Add(pre)
Events.OnPostUIDraw.Add(post)
Events.OnTick.Add(tick)
Events.OnRenderTick.Add(rt)
-- a root drawn on top of the event boxes' place
local over = mk(10, 290, 60, 20, 0.3, 0.3, 0.3, "over") over:addToUIManager()
P.wait(5)
P.shot("render_order_initial")
A:bringToTop()
P.wait(3)
P.shot("render_order_A_brought_to_top")
P.emit("event_counts", seen)
Events.OnPreUIDraw.Remove(pre) Events.OnPostUIDraw.Remove(post) Events.OnTick.Remove(tick) Events.OnRenderTick.Remove(rt)
for _, p in ipairs({bg, A, B, C, top, back, par, over}) do p:removeFromUIManager() end
