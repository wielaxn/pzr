-- context: menu
-- Colour quantisation and blending. Spec: drawing D3 D7 D8 D9. Background is mid grey; rows of rectangles with alpha steps and channel values.
local panel = ISPanel:new(0, 0, getCore():getScreenWidth(), getCore():getScreenHeight())
panel.backgroundColor = {r = 0.5, g = 0.5, b = 0.5, a = 1}
panel.borderColor = {r = 0, g = 0, b = 0, a = 0}
function panel:render()
	-- row 1: white over grey at alpha 0, 0.1 ... 1.0 and 0.999
	local alphas = {0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.999, 1.0}
	for i, a in ipairs(alphas) do self:drawRect(10 + (i - 1) * 40, 10, 36, 30, a, 1, 1, 1) end
	-- row 2: black over grey
	for i, a in ipairs(alphas) do self:drawRect(10 + (i - 1) * 40, 50, 36, 30, a, 0, 0, 0) end
	-- row 3: channel values on black background strip
	self:drawRect(0, 90, 600, 40, 1, 0, 0, 0)
	local vals = {0, 0.1, 0.2, 0.25, 0.3, 0.5, 0.7, 0.9, 0.999, 1.0, 1.5, -0.5}
	for i, v in ipairs(vals) do self:drawRect(10 + (i - 1) * 40, 95, 36, 30, 1, v, v, v) end
	-- row 4: overlapping translucent rectangles (blend order)
	self:drawRect(10, 150, 60, 60, 0.5, 1, 0, 0)
	self:drawRect(40, 170, 60, 60, 0.5, 0, 0, 1)
	self:drawRect(110, 150, 60, 60, 1, 1, 1, 0)
	self:drawRect(130, 170, 60, 60, 0.25, 0, 1, 1)
	-- row 5: texture with alpha tint
	local t = getTexture("Item_Axe")
	if t then
		for i, a in ipairs({1, 0.5, 0.25, 0.1}) do self:drawTexture(t, 300 + (i - 1) * 50, 150, a, 1, 1, 1) end
		self:drawTexture(t, 500, 150, 1, 1, 0, 0)
		self:drawTexture(t, 550, 150, 1, 0.5, 0.5, 1)
	end
	-- row 6: child alpha does not combine with parent alpha (engine has none): a "half alpha" parent rectangle and a full child rectangle
	self:drawRect(10, 250, 100, 40, 0.5, 1, 1, 1)
	self:drawRect(30, 260, 40, 20, 1, 1, 0, 0)
end
panel:initialise() panel:instantiate() panel:addToUIManager()
P.wait(5)
P.shot("alpha_blend")
panel:removeFromUIManager()
