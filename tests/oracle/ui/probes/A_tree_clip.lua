-- context: menu
-- Rules T25, T26: stencil clipping of drawing inside a parent; no automatic clipping of children; screenshots for the pixel comparison.
local par = ISPanel:new(200, 200, 100, 100); par:initialise(); par:instantiate()
par.background = false
local kid = ISPanel:new(60, 60, 100, 100); kid:initialise(); kid:instantiate()   -- sticks out of the parent
kid.backgroundColor = { r = 0, g = 0, b = 1, a = 1 }
par:addChild(kid)
par:addToUIManager()
P.wait(3)
P.shot("tree_clip_child_sticks_out")
par.prerender = function(self)
	self:setStencilRect(10, 10, 50, 50)
	self:drawRect(0, 0, 100, 100, 1, 1, 0, 0)
	self:setStencilRect(30, 30, 50, 50)      -- nested: intersection with the first
	self:drawRect(0, 0, 100, 100, 1, 0, 1, 0)
	self:clearStencilRect()
	self:clearStencilRect()
	self:drawRect(80, 0, 10, 10, 1, 1, 1, 1) -- outside any clip
end
P.wait(3)
P.shot("tree_clip_nested_stencil")
par:removeFromUIManager()
P.wait(2)
