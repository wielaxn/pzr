-- context: world
-- Object highlight tint, formula (task OBJ-HIGHLIGHT, 2026-11-17). Four objects of opaque appliance and furniture sprites are put on lit squares near the player; for each the highlight is set with a
-- long series of colours and alphas, a picture each (the pixels where the all-black tint is black are the object's opaque pixels). Rows: `option`, `object`, `done`. Shots `h2_<object>_<case>`.
-- Public Lua API only; the world gets four objects on free squares.
local core = getCore()
local player = getSpecificPlayer(0)
local ui = UIManager.getUI()
for i = 0, ui:size() - 1 do
	local t = ui:get(i):getTable()
	if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
end
P.wait(60)
local function str(f) local ok, v = pcall(f) return ok and tostring(v) or "err" end
P.emit("option", { obj = str(function() return core:getObjectHighlitedColor() end), item = str(function() return core:getWorldItemHighlightColor() end) })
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
local door = nearestDoor(math.floor(player:getX()), math.floor(player:getY()), 40)
if not door then P.emit("done", { error = "no door" }) return end
local ds = door:getSquare()
local standX, standY = ds:getX() + 0.5, ds:getY() + 0.5
if door:getNorth() then standY = standY - 1 else standX = standX - 1 end
player:setX(standX) player:setY(standY) P.call(player, "setLx", standX) P.call(player, "setLy", standY)
P.wait(240)
local cx, cy = math.floor(standX), math.floor(standY)
local function seen(sq) local ok, v = pcall(function() return sq:isCouldSee(0) end) return ok and v end
local function light(sq) local ok, v = pcall(function() return sq:getLightLevel(0) end) return ok and v or -1 end
local function onScreen(px, py) return px > 150 and px < 1130 and py > 100 and py < 600 end
-- seen free squares near the player in good light, at least two squares apart, so the objects do not hide one another
local candidates = {}
local census = {}
for ox = -6, 6 do
	for oy = -6, 6 do
		local sq = getCell():getGridSquare(cx + ox, cy + oy, 0)
		if sq then census[#census + 1] = (seen(sq) and "s" or "u") .. (sq:isFree(false) and "f" or "x") .. string.format("%.2f", light(sq)) end
		if sq and sq:isFree(false) and light(sq) > 0.6 and not (math.abs(ox) <= 1 and math.abs(oy) <= 1) then
			local px, py = ISCoordConversion.ToScreen(sq:getX() + 0.5, sq:getY() + 0.5, 0.4)
			if onScreen(px, py) then candidates[#candidates + 1] = { sq = sq, light = light(sq), px = px, py = py, ox = ox, oy = oy } end
		end
	end
end
table.sort(candidates, function(a, b) return a.light > b.light end)
local chosen = {}
for _, c in ipairs(candidates) do
	local apart = true
	for _, k in ipairs(chosen) do if math.max(math.abs(k.ox - c.ox), math.abs(k.oy - c.oy)) < 2 then apart = false end end
	if apart and #chosen < 6 then chosen[#chosen + 1] = c end
end
P.emit("object", { candidates = #candidates, chosen = #chosen, census = table.concat(census, " ") })
local SPRITES = { "appliances_refrigeration_01_0", "appliances_refrigeration_01_4", "appliances_laundry_01_2", "furniture_storage_01_12", "appliances_refrigeration_01_12", "appliances_refrigeration_01_8" }
local made = {}
for i, c in ipairs(chosen) do
	local ok, obj = pcall(function()
		local o = IsoObject.new(getCell(), c.sq, SPRITES[i])
		c.sq:AddTileObject(o)
		return o
	end)
	if ok and obj then
		made[#made + 1] = { obj = obj, c = c, name = "o" .. i }
		P.emit("object", { name = "o" .. i, sprite = SPRITES[i], square = c.sq:getX() .. "," .. c.sq:getY(), light = c.light, px = c.px, py = c.py })
	else
		P.emit("error", { call = "IsoObject.new", msg = tostring(obj) })
	end
end
local function shoot(name, case)
	P.wait(30)
	P.shot("h2_" .. name .. "_" .. case)
	P.wait(2)
end
local COLOURS = {
	{ "default" }, { "white", 1, 1, 1, 1 }, { "black", 0, 0, 0, 1 },
	{ "g12", 0.125, 0.125, 0.125, 1 }, { "g25", 0.25, 0.25, 0.25, 1 }, { "g38", 0.375, 0.375, 0.375, 1 }, { "g50", 0.5, 0.5, 0.5, 1 }, { "g62", 0.625, 0.625, 0.625, 1 },
	{ "g75", 0.75, 0.75, 0.75, 1 }, { "g88", 0.875, 0.875, 0.875, 1 },
	{ "red", 1, 0, 0, 1 }, { "red75", 0.75, 0, 0, 1 }, { "red50", 0.5, 0, 0, 1 }, { "red25", 0.25, 0, 0, 1 },
	{ "green", 0, 1, 0, 1 }, { "green75", 0, 0.75, 0, 1 }, { "green50", 0, 0.5, 0, 1 }, { "green25", 0, 0.25, 0, 1 },
	{ "blue", 0, 0, 1, 1 }, { "blue75", 0, 0, 0.75, 1 }, { "blue50", 0, 0, 0.5, 1 }, { "blue25", 0, 0, 0.25, 1 },
	{ "yellow", 1, 1, 0, 1 }, { "magenta", 1, 0, 1, 1 }, { "cyan", 0, 1, 1, 1 }, { "orange", 1, 0.5, 0, 1 }, { "purple", 0.5, 0, 0.5, 1 }, { "olive", 0.5, 0.5, 0, 1 }, { "teal", 0, 0.5, 0.5, 1 },
	{ "white_a25", 1, 1, 1, 0.25 }, { "white_a50", 1, 1, 1, 0.5 }, { "white_a75", 1, 1, 1, 0.75 },
	{ "black_a25", 0, 0, 0, 0.25 }, { "black_a50", 0, 0, 0, 0.5 }, { "black_a75", 0, 0, 0, 0.75 },
	{ "red_a50", 1, 0, 0, 0.5 }, { "green_a50", 0, 1, 0, 0.5 }, { "default_a50", 0.9, 1.0, 0.0, 0.5 }, { "alpha0", 1, 0, 0, 0 },
}
P.mouse(1200, 100) P.wait(20)
for _, m in ipairs(made) do
	shoot(m.name, "off")
	for _, spec in ipairs(COLOURS) do
		if spec[2] then m.obj:setHighlightColor(spec[2], spec[3], spec[4], spec[5]) end
		m.obj:setHighlighted(true, false)
		shoot(m.name, spec[1])
		m.obj:setHighlighted(false, false)
	end
	shoot(m.name, "off2")
end
P.emit("done", { objects = #made })
