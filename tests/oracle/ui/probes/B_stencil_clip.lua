-- context: menu
-- Clip rectangles, nesting (intersection), circle clip, suspend/resume, fractional rectangles, scroll with children. Spec: drawing D30 D31.
local panel = ISPanel:new(0, 0, getCore():getScreenWidth(), getCore():getScreenHeight())
panel.backgroundColor = {r = 0.1, g = 0.1, b = 0.1, a = 1}
panel.borderColor = {r = 0, g = 0, b = 0, a = 0}
local list
function panel:render()
	-- 1 single clip rectangle with an overlapping big rect and text
	self:setStencilRect(10, 10, 100, 60)
	self:drawRect(0, 0, 300, 300, 1, 0.8, 0.2, 0.2)
	self:drawText("clipped text clipped text clipped", 5, 30, 1, 1, 1, 1, UIFont.Small)
	self:clearStencilRect()
	self:drawRect(120, 10, 20, 20, 1, 0, 1, 0) -- after clear: unclipped
	-- 2 nested: intersection
	self:setStencilRect(200, 10, 100, 100)
	self:setStencilRect(250, 50, 100, 100)
	self:drawRect(0, 0, 600, 300, 1, 0.2, 0.2, 0.9)
	self:clearStencilRect()
	self:drawRect(200, 120, 20, 5, 1, 1, 1, 0) -- inside the first only
	self:clearStencilRect()
	self:drawRect(420, 10, 20, 20, 1, 1, 0, 1)
	-- 3 circle
	self:setStencilCircle(500, 10, 80, 80)
	self:drawRect(480, 0, 140, 120, 1, 1, 0.6, 0)
	self:clearStencilRect()
	-- 4 fractional clip rectangle
	self:setStencilRect(10.9, 150.9, 50.9, 30.9)
	self:drawRect(0, 140, 200, 60, 1, 0, 0.8, 0.8)
	self:clearStencilRect()
	-- 5 suspend / resume inside a clip
	self:setStencilRect(100, 150, 80, 40)
	self:drawRect(90, 150, 20, 10, 1, 1, 1, 1)
	self:suspendStencil()
	self:drawRect(90, 165, 20, 10, 1, 1, 0, 0)
	self:resumeStencil()
	self:drawRect(90, 180, 20, 10, 1, 0, 0, 1)
	self:clearStencilRect()
	-- 6 unpaired set (cleared at next frame start): not drawn here; see B_render_order
	-- 7 alpha inside clip
	self:setStencilRect(300, 150, 60, 40)
	self:drawRect(290, 150, 100, 20, 0.5, 1, 1, 1)
	self:clearStencilRect()
end
panel:initialise() panel:instantiate() panel:addToUIManager()
-- scrolling child list with its own clip
list = ISScrollingListBox:new(400, 150, 200, 120)
list:initialise() list:instantiate()
list.drawBorder = true
for i = 1, 20 do list:addItem("item " .. i, i) end
panel:addChild(list)
P.wait(5)
P.shot("stencil_clip")
list:setYScroll(-40)
P.wait(3)
P.shot("stencil_clip_scrolled")
panel:removeFromUIManager()
