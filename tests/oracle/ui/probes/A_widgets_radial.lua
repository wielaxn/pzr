-- context: menu
-- Rules W16, W17, W18: radial menu hit test by radius band and angle for several slice counts; screenshot.
local function row(menu, r)
	local out = {}
	for a = 0, 345, 15 do
		local rad = math.rad(a)
		out[#out + 1] = a .. "=" .. menu:getSliceIndexFromMouse(math.floor(100 + r * math.cos(rad) + 0.5), math.floor(100 + r * math.sin(rad) + 0.5))
	end
	return out
end
for _, n in ipairs({ 1, 2, 3, 4, 6, 8 }) do
	local m = RadialMenu.new(300, 200, 50, 100)
	for i = 1, n do m:addSlice("Slice " .. i, nil) end
	P.emit("slices_" .. n .. "_r75", row(m, 75))
	P.emit("slices_" .. n .. "_radii", { hole = m:getSliceIndexFromMouse(100 + 40, 100), outside = m:getSliceIndexFromMouse(100 + 110, 100), inner = m:getSliceIndexFromMouse(100 + 50, 100), outer = m:getSliceIndexFromMouse(100 + 100, 100) })
end
local m = RadialMenu.new(300, 200, 50, 100)
for i = 1, 5 do m:addSlice("Slice " .. i, nil) end
UIManager.AddUI(m); m:setVisible(true)
P.wait(20)
P.shot("radial_five_slices")
UIManager.RemoveElement(m)
P.wait(2)
