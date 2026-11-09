-- context: menu
-- Name resolution, nil results, identity, case, shadowing of loose files. Spec: spec/ui/textures.md X1-X8 X17.
local function try(f, ...)
	local ok, v = pcall(f, ...)
	if ok then return v end
	return nil, v
end
local names = {
	"media/ui/Box_Top.png", "Box_Top", "Box_Top.png", "media/ui/box_top.png", "BOX_TOP", "media\\ui\\Box_Top.png", "some/dir/Box_Top.png",
	"white.png", "media/white.png", "media/ui/white.png", "black", "black.png",
	"media/ui/whitebar.png", "whitebar", -- loose file shadowed by a pack texture of the same bare name
	"media/ui/Admin_Icon.png", "Admin_Icon", "media/ui/admin_icon.png", -- loose file not in any pack
	"media/ui/circle.png", "media/ui/cursor_white.png", "media/ui/inventoryPanes/Button_Close.png",
	"Item_Axe", "Item_Axe.png", "media/textures/Item_Axe.png", "Item_Hammer",
	"nonexistent_zz", "media/ui/nonexistent_zz.png", "", "nodot", "has.dot.but.missing", "../etc/passwd", "media/../media/ui/circle.png",
	"media/textures/Foraging/eyeconOff_Shade.png", "Foraging/eyeconOff_Shade.png",
}
local seen = {}
for i, n in ipairs(names) do
	local t, err = try(getTexture, n)
	local rec = {name = n, found = t ~= nil}
	if t then
		rec.w, rec.h, rec.wo, rec.ho = t:getWidth(), t:getHeight(), t:getWidthOrig(), t:getHeightOrig()
		rec.ox, rec.oy, rec.tname, rec.ready = t:getOffsetX(), t:getOffsetY(), t:getName(), t:isReady() and true or false
		rec.same = {}
		for j = 1, #seen do
			if rawequal(seen[j].t, t) then rec.same[#rec.same + 1] = seen[j].i end
		end
		seen[#seen + 1] = {t = t, i = i}
	else
		rec.err = err and tostring(err) or "nil"
	end
	P.emit("get", rec)
end
-- repeated calls: same object?
local a, b = getTexture("Box_Top"), getTexture("Box_Top")
P.emit("repeat", {same = rawequal(a, b)})
-- tryGetTexture
for _, n in ipairs({"Foraging/eyeconOff_Shade.png", "Foraging/eyeconOff_Shade", "Item_Axe", "nonexistent_zz", "../x"}) do
	local t = try(tryGetTexture, n)
	P.emit("try", {name = n, found = t ~= nil, w = t and t:getWidth() or -1, tname = t and t:getName() or ""})
end
-- save dir
for _, p in ipairs({{"thumb.png", ".."}, {"../x.png", "Sandbox"}, {"thumb.png", "NoSuchSaveZz"}}) do
	local t = try(getTextureFromSaveDir, p[1], p[2])
	P.emit("savedir", {file = p[1], save = p[2], found = t ~= nil})
end
-- white texture
local w = getTexture("white.png")
if w then P.emit("white", {w = w:getWidth(), h = w:getHeight(), solid = w:isSolid() and true or false}) end
