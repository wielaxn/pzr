-- context: menu
-- Size, original size, offsets, texture coordinates, solid flag for a fixed list. Spec: textures X11 X13 X14.
local names = {"Box_Top", "Box_TopLeft", "Box_Center", "black", "Item_Axe", "Item_Hammer", "Item_Bag_DuffelBag", "media/ui/circle.png",
	"media/ui/cursor_white.png", "media/ui/inventoryPanes/Button_Close.png", "white.png", "media/ui/Admin_Icon.png", "Icon_music_notes",
	"media/ui/Container_Counter.png"}
for _, n in ipairs(names) do
	local t = getTexture(n)
	if t then
		P.emit("tex", {name = n, w = t:getWidth(), h = t:getHeight(), wo = t:getWidthOrig(), ho = t:getHeightOrig(), ox = t:getOffsetX(), oy = t:getOffsetY(),
			whw = t:getWidthHW(), hhw = t:getHeightHW(), xs = t:getXStart(), xe = t:getXEnd(), ys = t:getYStart(), ye = t:getYEnd(),
			solid = t:isSolid() and true or false, alpha = t:getUseAlphaChannel() and true or false, ready = t:isReady() and true or false,
			valid = t:isValid() and true or false, realw = t:getRealWidth(), realh = t:getRealHeight(), tname = t:getName()})
	else
		P.emit("tex", {name = n, missing = true})
	end
end
