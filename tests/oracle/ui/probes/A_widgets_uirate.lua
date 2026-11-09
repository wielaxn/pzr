-- context: menu
-- Rule W20 / T22b: how many times the root render reaches an element per frame, against the options.
local renders, updates = 0, 0
local p = ISPanel:new(100, 100, 50, 50); p:initialise(); p:instantiate()
p.render = function() renders = renders + 1 end
p.update = function() updates = updates + 1 end
p:addToUIManager()
P.wait(3)
renders, updates = 0, 0
local t0 = getTimestampMs()
for i = 1, 300 do P.wait(1) end
local dt = getTimestampMs() - t0
P.emit("rates", { frames = 300, renders = renders, updates = updates, elapsedMs = dt, uiRenderFPS = getCore():getOptionUIRenderFPS(), offscreen = getCore():getOptionUIFBO(),
	fpsCap = getPerformance():getFramerate(), avgFps = getAverageFPS() })
p:removeFromUIManager()
P.wait(2)
