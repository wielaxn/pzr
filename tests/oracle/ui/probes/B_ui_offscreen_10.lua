-- context: world
-- Interface redraw rate with uiRenderFPS 10 and with the off-screen picture off; counts renders of a panel over 120 frames. Spec: render-stage G12.
local core = getCore()
local function run(label)
	local count, frames = 0, 0
	local p = ISPanel:new(0, 0, 50, 50)
	p:initialise() p:instantiate()
	function p:render() count = count + 1 end
	p:addToUIManager()
	P.wait(120)
	P.emit("renders", {label = label, frames = 120, renders = count, fps = getAverageFPS(), uiFbo = core:getOptionUIFBO() and true or false, uiFps = core:getOptionUIRenderFPS()})
	p:removeFromUIManager()
end
local fbo0, fps0 = core:getOptionUIFBO(), core:getOptionUIRenderFPS()
core:setOptionUIRenderFPS(10)
P.wait(10)
run("uiFps10")
core:setOptionUIRenderFPS(30)
P.wait(10)
run("uiFps30")
core:setOptionUIFBO(false)
P.wait(10)
run("fbo_off")
core:setOptionUIFBO(fbo0)
core:setOptionUIRenderFPS(fps0)
