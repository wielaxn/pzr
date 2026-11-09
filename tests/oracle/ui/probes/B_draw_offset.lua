-- context: menu
-- Draw methods that ignore the element's position: four-corner texture draw and polygon; scroll applied to others. Spec: drawing D13 D23 D24.
local root = ISPanel:new(0, 0, getCore():getScreenWidth(), getCore():getScreenHeight())
root.backgroundColor = {r = 0, g = 0, b = 0, a = 1}
root.borderColor = {r = 0, g = 0, b = 0, a = 0}
root:initialise() root:instantiate() root:addToUIManager()
local el = ISPanel:new(300, 200, 400, 300)
el.backgroundColor = {r = 0.2, g = 0.2, b = 0.2, a = 1}
el.borderColor = {r = 0, g = 0, b = 0, a = 0}
function el:render()
	local t = getTexture("Item_Axe")
	-- the same call at (20,20) in each method: where does it land relative to the element origin (300,200)?
	self:drawTextureAllPoint(t, 20, 20, 84, 20, 84, 84, 20, 84, 1, 1, 1, 1)
	self:drawPolygon(t, 120, 20, 184, 20, 184, 84, 120, 84, 1, 1, 1, 1)
	self.javaObject:DrawTextureAngle(t, 250, 50, 0)
	self:drawTexture(t, 20, 120, 1, 1, 1, 1)
	self:drawRect(120, 120, 20, 20, 1, 1, 0, 0)
end
el:initialise() el:instantiate()
root:addChild(el)
P.wait(3)
P.shot("draw_offset_unscrolled")
pcall(function() el.javaObject:setYScroll(-30) el.javaObject:setXScroll(-40) end)
P.emit("scroll_set", {y = el.javaObject:getYScroll(), x = el.javaObject:getXScroll()})
P.wait(3)
P.shot("draw_offset_scrolled")
root:removeFromUIManager()
