-- context: world
-- Object highlight flags (task OBJ-HIGHLIGHT, 2026-11-17): what the setters of every overload do to the flags the getters answer, over frames. The nearest door is the object. Rows `flags`.
-- Public Lua API only; nothing is drawn that a picture is taken of.
local player = getSpecificPlayer(0)
local function nearestDoor(cx, cy, most)
	for r = 0, most do
		for dx = -r, r do
			for dy = -r, r do
				if math.max(math.abs(dx), math.abs(dy)) == r then
					local sq = getCell():getGridSquare(cx + dx, cy + dy, 0)
					if sq then
						local objects = sq:getObjects()
						for i = 0, objects:size() - 1 do if instanceof(objects:get(i), "IsoDoor") then return objects:get(i) end end
					end
				end
			end
		end
	end
end
local o = nearestDoor(math.floor(player:getX()), math.floor(player:getY()), 40)
if not o then P.emit("done", { error = "no door" }) return end
local function read(name, ...)
	local args = { ... }
	local ok, v = pcall(function() return o[name](o, unpack(args)) end)
	return ok and tostring(v) or "err"
end
local function state()
	return table.concat({ read("isHighlighted"), read("isHighlighted", 0), read("isHighlighted", 1), read("isHighlighted", 2), read("isHighlighted", 3) }, "/")
end
local function reset() pcall(function() o:setHighlighted(false, false) end) P.wait(3) end
local function frames(case, set)
	reset()
	local ok, e = pcall(set)
	local series = {}
	for f = 0, 7 do series[#series + 1] = state() P.wait(1) end
	P.emit("flags", { case = case, ok = ok, err = ok and "" or tostring(e), series = table.concat(series, " ") })
end
frames("one_arg_true", function() o:setHighlighted(true) end)
frames("true_false", function() o:setHighlighted(true, false) end)
frames("true_true", function() o:setHighlighted(true, true) end)
frames("p0_true", function() o:setHighlighted(0, true) end)
frames("p0_true_false", function() o:setHighlighted(0, true, false) end)
frames("p0_true_true", function() o:setHighlighted(0, true, true) end)
frames("p1_true_false", function() o:setHighlighted(1, true, false) end)
-- turning off one player, all players
reset()
o:setHighlighted(true, false) o:setHighlighted(0, false, false)
P.emit("flags", { case = "all_on_p0_off", state = state() })
reset()
o:setHighlighted(0, true, false) o:setHighlighted(false, false)
P.emit("flags", { case = "p0_on_all_off", state = state() })
reset()
-- colours: per overload, the getters
local function colourRead(label)
	P.emit("flags", { case = "colour_" .. label, c = read("getHighlightColor"), c0 = read("getHighlightColor", 0), c1 = read("getHighlightColor", 1) })
end
colourRead("default")
pcall(function() o:setHighlightColor(0.1, 0.2, 0.3, 0.4) end) colourRead("floats_all")
pcall(function() o:setHighlightColor(1, 0.5, 0.25, 1) end) colourRead("floats_all2")
pcall(function() o:setHighlightColor(0, 0.7, 0.2, 0.3, 0.9) end) colourRead("p0_floats")
pcall(function() o:setHighlightColor(1, 0.9, 0.8, 0.7, 0.6) end) colourRead("p1_floats")
pcall(function() o:setHighlightColor(ColorInfo.new(0.2, 0.4, 0.6, 0.8)) end) colourRead("colorinfo_all")
pcall(function() o:setHighlightColor(0, ColorInfo.new(0.9, 0.1, 0.5, 0.3)) end) colourRead("p0_colorinfo")
pcall(function() o:setHighlightColor(Color.new(0.3, 0.6, 0.9, 1.0)) end) colourRead("color_all")
-- outline flags and colours
local function outRead(label)
	P.emit("flags", { case = "outline_" .. label, on = read("isOutlineHighlight"), on0 = read("isOutlineHighlight", 0), on1 = read("isOutlineHighlight", 1),
		att = read("isOutlineHlAttached"), att0 = read("isOutlineHlAttached", 0), att1 = read("isOutlineHlAttached", 1),
		col0 = read("getOutlineHighlightCol", 0), col1 = read("getOutlineHighlightCol", 1), col = read("getOutlineHighlightCol") })
end
outRead("default")
pcall(function() o:setOutlineHighlight(true) end) outRead("on_all")
pcall(function() o:setOutlineHighlight(false) end) outRead("off_all")
pcall(function() o:setOutlineHighlight(1, true) end) outRead("p1_on")
pcall(function() o:setOutlineHighlight(1, false) end)
pcall(function() o:setOutlineHlAttached(true) end) outRead("att_all")
pcall(function() o:setOutlineHlAttached(false) end)
pcall(function() o:setOutlineHlAttached(0, true) end) outRead("att_p0")
pcall(function() o:setOutlineHlAttached(0, false) end)
pcall(function() o:setOutlineHighlightCol(0.2, 0.4, 0.6, 0.8) end) outRead("col_floats_all")
pcall(function() o:setOutlineHighlightCol(1, 1, 0, 0, 1) end) outRead("col_p1_floats")
pcall(function() o:setOutlineHighlightCol(0, ColorInfo.new(0, 1, 0, 1)) end) outRead("col_p0_colorinfo")
pcall(function() o:setOutlineHighlightCol(ColorInfo.new(0, 0, 1, 0.5)) end) outRead("col_colorinfo_all")
P.emit("done", { door = tostring(o:getSpriteName()) })
