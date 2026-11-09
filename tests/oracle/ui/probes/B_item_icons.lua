-- context: menu
-- Item icon textures by full type. Spec: textures X18, drawing D18.
local types = {"Base.Axe", "Base.Hammer", "Base.Apple", "Base.Pistol", "Base.Bag_DuffelBag", "Base.Key1", "Base.Shirt_Denim", "Base.Tshirt_DefaultTEXTURE_TINT", "Base.Hat_Cowboy", "Base.NotAnItem"}
for _, ty in ipairs(types) do
	local ok, t = pcall(getItemTex, ty)
	local ok2, nm = pcall(getItemTextureName, ty)
	P.emit("icon", {type = ty, found = ok and t ~= nil, w = (ok and t) and t:getWidth() or -1, h = (ok and t) and t:getHeight() or -1,
		wo = (ok and t) and t:getWidthOrig() or -1, name = ok2 and tostring(nm) or "ERR"})
end
-- clothing with palettes: repeated calls may differ (random palette choice)
for _, ty in ipairs({"Base.Tshirt_DefaultTEXTURE_TINT", "Base.Shirt_Denim", "Base.Jacket_Padded"}) do
	local seen, order = {}, {}
	for i = 1, 20 do
		local ok, nm = pcall(getItemTextureName, ty)
		nm = ok and tostring(nm) or "ERR"
		if not seen[nm] then seen[nm] = 0 order[#order + 1] = nm end
		seen[nm] = seen[nm] + 1
	end
	local counts = {}
	for i, nm in ipairs(order) do counts[i] = seen[nm] end
	P.emit("icon_repeat", {type = ty, names = order, counts = counts})
end
-- picture: icon drawn in boxes of unequal ratio
local items = {}
local panel = ISPanel:new(0, 0, getCore():getScreenWidth(), getCore():getScreenHeight())
panel.backgroundColor = {r = 0.3, g = 0.3, b = 0.3, a = 1}
panel.borderColor = {r = 0, g = 0, b = 0, a = 0}
function panel:render()
	local t = getTexture("Item_Axe")
	if not t then return end
	local boxes = {{20, 20, 64, 64}, {120, 20, 128, 32}, {300, 20, 32, 128}, {20, 150, 40, 40}}
	for i, b in ipairs(boxes) do
		self:drawRectBorder(b[1], b[2], b[3], b[4], 1, 1, 0, 0)
		self:drawTextureScaledAspect(t, b[1], b[2], b[3], b[4], 1, 1, 1, 1)
		self:drawRectBorder(b[1] + 400, b[2], b[3], b[4], 1, 1, 0, 0)
		self.javaObject:DrawTextureIcon(t, b[1] + 400, b[2], b[3], b[4], 1, 1, 1, 1)
		self:drawRectBorder(b[1] + 800, b[2], b[3], b[4], 1, 1, 0, 0)
		self:drawTextureScaledAspect2(t, b[1] + 800, b[2], b[3], b[4], 1, 1, 1, 1)
		self:drawRectBorder(b[1] + 400, b[2] + 300, b[3], b[4], 1, 1, 0, 0)
		self:drawTextureScaledAspect3(t, b[1] + 400, b[2] + 300, b[3], b[4], 1, 1, 1, 1)
	end
end
panel:initialise() panel:instantiate() panel:addToUIManager()
P.wait(5)
P.shot("icon_boxes")
panel:removeFromUIManager()
