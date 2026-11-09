-- context: menu
-- Filtering when enlarged and reduced: a pack texture, a loose file and a font glyph. Spec: textures X9, drawing D33.
local panel = ISPanel:new(0, 0, getCore():getScreenWidth(), getCore():getScreenHeight())
panel.backgroundColor = {r = 0.25, g = 0.25, b = 0.25, a = 1}
panel.borderColor = {r = 0, g = 0, b = 0, a = 0}
function panel:render()
	local pack = getTexture("Item_Axe")
	local loose = getTexture("media/ui/Admin_Icon.png")
	local list = {pack, loose}
	for r, t in ipairs(list) do
		if t then
			local w, h = t:getWidth(), t:getHeight()
			local y = 20 + (r - 1) * 220
			self:drawTexture(t, 10, y, 1, 1, 1, 1)
			self:drawTextureScaled(t, 60, y, w * 3, h * 3, 1, 1, 1, 1)
			self:drawTextureScaled(t, 60 + w * 3 + 20, y, w * 3 + 0.5, h * 3, 1, 1, 1, 1)
			self:drawTextureScaled(t, 260, y, math.floor(w / 2), math.floor(h / 2), 1, 1, 1, 1)
			self:drawTextureScaled(t, 300, y, math.floor(w * 1.5), math.floor(h * 1.5), 1, 1, 1, 1)
			self:drawTextureScaled(t, 360, y, math.floor(w * 8), math.floor(h * 8), 1, 1, 1, 1)
		end
	end
	self:drawTextZoomed("Zoomed glyphs 2.0", 10, 450, 2.0, 1, 1, 1, 1, UIFont.Small)
	self:drawTextZoomed("Zoomed glyphs 0.75", 10, 490, 0.75, 1, 1, 1, 1, UIFont.Small)
end
panel:initialise() panel:instantiate() panel:addToUIManager()
P.wait(5)
P.shot("scale_filter")
panel:removeFromUIManager()
