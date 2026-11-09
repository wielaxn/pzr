-- context: menu
-- Rectangles, textures, sub-rectangles, tiles, flips, fractional and negative arguments, skip rules on a flat background. Spec: drawing D1 D2 D5 D6 D11-D21.
local panel = ISPanel:new(0, 0, getCore():getScreenWidth(), getCore():getScreenHeight())
panel.backgroundColor = {r = 0, g = 0, b = 0, a = 1}
panel.borderColor = {r = 0, g = 0, b = 0, a = 0}
local child
function panel:render()
	local tex = getTexture("Item_Axe") or getTexture("white.png")
	-- 1 rectangles: whole, fractional position, fractional size
	self:drawRect(10, 10, 20, 10, 1, 1, 1, 1)
	self:drawRect(40.5, 10.5, 20, 10, 1, 1, 1, 1)
	self:drawRect(70.9, 10.9, 20.9, 10.9, 1, 1, 1, 1)
	self:drawRect(100.5, 10, 20.4, 10, 1, 0, 1, 0)
	self:drawRect(130, 10, -20, 10, 1, 1, 0, 0) -- negative width
	self:drawRect(160, 10, 20, -10, 1, 0, 0, 1) -- negative height
	self:drawRect(190, 10, 0, 10, 1, 1, 1, 1) -- zero width
	self:drawRect(-10.6, 40, 30, 5, 1, 1, 1, 1) -- negative fractional x
	-- 2 borders
	self:drawRectBorder(10, 60, 40, 30, 1, 1, 1, 1)
	self:drawRectBorder(60, 60, 1, 1, 1, 1, 1, 1)
	-- 3 textures: plain, scaled, uniform, tinted, flipped, sub, tiled
	self:drawTexture(tex, 10, 110, 1, 1, 1, 1)
	self:drawTexture(tex, 60.7, 110.7, 1, 1, 1, 1)
	self:drawTextureScaled(tex, 110, 110, 64, 64, 1, 1, 1, 1)
	self:drawTextureScaled(tex, 190, 110, 16, 16, 1, 1, 1, 1)
	self:drawTextureScaledUniform(tex, 230, 110, 1.5, 1, 1, 1, 1)
	self:drawTexture(tex, 300, 110, 1, 1, 0.5, 0.5)
	self.javaObject:DrawTexture_FlippedX(tex, 340, 110, tex:getWidth(), tex:getHeight(), Color.new(1, 1, 1, 1))
	self:drawSubTexture(tex, 14, 0, 16, 14, 380, 110, 32, 28, 1, 1, 1, 1)
	self:drawSubTexture(tex, 14, 0, 16, 14, 420.5, 110.5, 16, 14, 1, 1, 1, 1)
	self:drawTextureTiled(tex, 460, 110, 100, 70, 1, 1, 1, 1)
	self:drawTextureTiledX(tex, 580, 110, 100, 70, 1, 1, 1, 1)
	self:drawTextureTiledY(tex, 700, 110, 100, 70, 1, 1, 1, 1)
	self:drawTextureTiledYOffset(tex, 820, 113, 100, 70, 1, 1, 1, 1)
	-- 4 four-corner draw in screen coordinates, relative to nothing
	self:drawTextureAllPoint(tex, 20, 260, 84, 260, 84, 324, 20, 324, 1, 1, 1, 1)
	-- 5 skip rules: rectangles whose top is above/below the limits
	self:drawRect(200, -30, 40, 20, 1, 1, 0, 0) -- above screen: C skip when top + h < 0
	self:drawRect(250, -5, 40, 20, 1, 0, 1, 0) -- partly above
	-- 6 element position cut at each level
	if not child then
		child = ISPanel:new(10.9, 400.9, 100, 50)
		child.backgroundColor = {r = 0.5, g = 0.5, b = 0, a = 1}
		child.borderColor = {r = 0, g = 0, b = 0, a = 0}
		child:initialise() child:instantiate() child:setAnchorLeft(true)
		local grand = ISPanel:new(10.9, 10.9, 20, 20)
		grand.backgroundColor = {r = 1, g = 0, b = 1, a = 1}
		grand.borderColor = {r = 0, g = 0, b = 0, a = 0}
		grand:initialise() grand:instantiate()
		child:addChild(grand)
		self:addChild(child)
	end
end
panel:initialise() panel:instantiate() panel:addToUIManager()
P.wait(5)
P.shot("draw_primitives")
panel:removeFromUIManager()
