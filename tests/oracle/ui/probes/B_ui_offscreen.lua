-- context: world
-- How often a panel's render runs per rendered frame when the interface is drawn off-screen; counts renders over 120 frames. Spec: render-stage G12, scaling S13.
local core = getCore()
local count = 0
local p = ISPanel:new(0, 0, 50, 50)
p:initialise() p:instantiate()
function p:render() count = count + 1 end
p:addToUIManager()
local ticks = 0
local function tick() ticks = ticks + 1 end
Events.OnRenderTick.Add(tick)
P.emit("opts", {uiFbo = core:getOptionUIFBO() and true or false, uiFps = core:getOptionUIRenderFPS(), avgFps = getAverageFPS()})
local c0, t0 = count, ticks
P.wait(120)
P.emit("renders", {frames = 120, renders = count - c0, renderTicks = ticks - t0, avgFps = getAverageFPS()})
Events.OnRenderTick.Remove(tick)
p:removeFromUIManager()
