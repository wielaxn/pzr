-- context: menu
-- Line geometry, polygon, rotated texture. Spec: drawing D22 D23 D24.
local panel = ISPanel:new(0, 0, getCore():getScreenWidth(), getCore():getScreenHeight())
panel.backgroundColor = {r = 0, g = 0, b = 0, a = 1}
panel.borderColor = {r = 0, g = 0, b = 0, a = 0}
function panel:render()
	local w = getTexture("white.png")
	-- lines in the four directions and axis-parallel, thickness 1 and 3
	self:drawLine(w, 20, 20, 120, 20, 1, 1, 1, 1, 1)   -- horizontal, thickness 1
	self:drawLine(w, 20, 40, 120, 40, 3, 1, 1, 0, 0)   -- horizontal, thickness 3
	self:drawLine(w, 140, 20, 140, 120, 1, 1, 0, 1, 0) -- vertical
	self:drawLine(w, 160, 20, 260, 120, 1, 1, 1, 1, 1) -- down-right
	self:drawLine(w, 280, 20, 380, 120, 1, 1, 0.5, 1, 1)
	self:drawLine(w, 380, 20, 280, 120, 1, 1, 1, 0.5, 0)  -- down-left
	self:drawLine(w, 400, 120, 500, 20, 2, 1, 0, 1, 1)    -- up-right
	self:drawLine(w, 520, 120, 420, 20, 2, 1, 1, 1, 0)    -- up-left
	self:drawLine(nil, 540, 20, 640, 20, 1, 1, 1, 1, 1)   -- nil texture
	self:drawLine2(20, 150, 120, 150, 1, 1, 1, 1)
	-- polygon
	self:drawPolygon(w, 20, 200, 120, 210, 110, 280, 30, 270, 1, 0.5, 0.5, 1)
	local t = getTexture("Item_Axe")
	if t then
		self:drawPolygon(t, 160, 200, 260, 200, 260, 264, 160, 264, 1, 1, 1, 1)
		self:drawPolygon(t, 300, 200, 364, 210, 354, 274, 290, 264, 1, 1, 1, 1)
		-- rotated texture
		for i, a in ipairs({0, 30, 90, 180, 270, -45}) do
			self.javaObject:DrawTextureAngle(t, 80 + (i - 1) * 90, 380, a)
		end
		self:drawRect(79, 379, 3, 3, 1, 1, 0, 0)
	end
end
panel:initialise() panel:instantiate() panel:addToUIManager()
P.wait(5)
P.shot("line_polygon")
panel:removeFromUIManager()
