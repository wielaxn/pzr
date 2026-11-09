-- context: menu
-- Screen size, options, resolution list, mouse getters, resolution-change events, player rectangles. Spec: scaling S1 S2 S4 S6 S8 S12.
local core = getCore()
local function try(f, ...)
	local ok, v = pcall(f, ...)
	if ok then return v end
	return "ERR"
end
local changes = {}
local function onres(a, b, c, d) changes[#changes + 1] = a .. "x" .. b .. ">" .. c .. "x" .. d end
Events.OnResolutionChange.Add(onres)
P.emit("screen", {w = core:getScreenWidth(), h = core:getScreenHeight(), fullscreen = core:isFullScreen() and true or false,
	borderless = core:getOptionBorderlessWindow() and true or false, vsync = core:getOptionVSync() and true or false,
	uiFbo = core:getOptionUIFBO() and true or false, uiFps = core:getOptionUIRenderFPS(), fontSize = core:getOptionFontSize(),
	fontReal = core:getOptionFontSizeReal(), clockSize = core:getOptionClockSize(), zoom0 = core:getZoom(0), minZoom = core:getMinZoom(), maxZoom = core:getMaxZoom(),
	zoomLevels = tostring(core:getOptionZoomLevels2x()), lockCursor = core:getOptionLockCursorToWindow() and true or false})
local modes = core:getScreenModes()
local list = {}
local i = 1
while modes[i] do list[#list + 1] = tostring(modes[i]) i = i + 1 end
P.emit("modes", {count = #list, first = list[1] or "", list = list})
P.emit("offscreen", {w0 = core:getOffscreenWidth(0), h0 = core:getOffscreenHeight(0), tw = core:getOffscreenTrueWidth(), th = core:getOffscreenTrueHeight()})
P.emit("players", {n = getNumActivePlayers(), l = getPlayerScreenLeft(0), t = getPlayerScreenTop(0), w = getPlayerScreenWidth(0), h = getPlayerScreenHeight(0)})
P.mouse(200, 150)
P.wait(3)
P.emit("mouse_a", {x = getMouseX(), y = getMouseY(), xs = getMouseXScaled(), ys = getMouseYScaled()})
P.mouse(0, 0)
P.wait(3)
P.emit("mouse_b", {x = getMouseX(), y = getMouseY()})
P.mouse(core:getScreenWidth() - 1, core:getScreenHeight() - 1)
P.wait(3)
P.emit("mouse_c", {x = getMouseX(), y = getMouseY()})
-- anchors: a parent resized, children react
local parent = ISPanel:new(50, 50, 200, 100)
parent:initialise() parent:instantiate()
local kids = {}
local specs = {{"left", true, false, true, false}, {"right", false, true, true, false}, {"both", true, true, true, false}, {"bottom", true, false, false, true}, {"all", true, true, true, true}}
for _, s in ipairs(specs) do
	local k = ISPanel:new(10, 10, 40, 20)
	k:initialise() k:instantiate()
	k:setAnchorLeft(s[2]) k:setAnchorRight(s[3]) k:setAnchorTop(s[4]) k:setAnchorBottom(s[5])
	parent:addChild(k)
	kids[#kids + 1] = {s[1], k}
end
parent:addToUIManager()
P.wait(2)
parent:setWidth(260) parent:setHeight(140)
P.wait(3)
for _, k in ipairs(kids) do P.emit("anchor", {name = k[1], x = k[2]:getX(), y = k[2]:getY(), w = k[2]:getWidth(), h = k[2]:getHeight()}) end
parent:removeFromUIManager()
P.wait(60)
P.emit("res_changes", {count = #changes, list = changes})
Events.OnResolutionChange.Remove(onres)
