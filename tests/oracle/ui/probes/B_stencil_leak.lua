-- context: menu
-- An unpaired setStencilRect: does the clip survive into the next frames? RUN THIS PROBE LAST of a series: it blacks out the interface until a balanced set/clear pair runs
-- (the probe ends with one). Spec: drawing D30.
local panel = ISPanel:new(0, 0, getCore():getScreenWidth(), getCore():getScreenHeight())
panel.backgroundColor = {r = 0.1, g = 0.1, b = 0.1, a = 1}
panel.borderColor = {r = 0, g = 0, b = 0, a = 0}
local n = 0
function panel:render()
	n = n + 1
	if n == 1 then self:setStencilRect(600, 200, 100, 100) end
	self:drawRect(580, 220, 140, 20, 1, 1, 0, 0)
	self:drawRect(20, 20, 100, 100, 1, 0, 1, 0)
end
panel:initialise() panel:instantiate() panel:addToUIManager()
P.wait(1)
P.shot("stencil_leak_first")
P.wait(3)
P.shot("stencil_leak_a")
P.wait(3)
P.shot("stencil_leak_b")
panel:removeFromUIManager()
-- repair: a balanced pair resets the state
local fixer = ISPanel:new(0, 0, 10, 10)
function fixer:render() self:setStencilRect(0, 0, 5, 5) self:drawRect(0, 0, 5, 5, 1, 1, 1, 1) self:clearStencilRect() end
fixer:initialise() fixer:instantiate() fixer:addToUIManager()
P.wait(3)
P.shot("stencil_leak_repaired")
fixer:removeFromUIManager()
