-- context: world
-- Object highlight tint, hold-out and kinds (task OBJ-HIGHLIGHT, 2026-11-17). Fitted model of HL_tint2 is checked on the colours the game itself uses (the option colours), on random colours, at zoom 1 and 0.5, on
-- floor items and on the nearest door and window. Objects of appliance sprites are put on lit squares near the player. Rows: `option`, `object`, `item`, `kind`, `done`. Shots `h3_<name>_<case>`.
-- Public Lua API only; the world gets objects on free squares and a few floor items.
local core = getCore()
local player = getSpecificPlayer(0)
local ui = UIManager.getUI()
for i = 0, ui:size() - 1 do
	local t = ui:get(i):getTable()
	if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
end
P.wait(60)
local function str(f) local ok, v = pcall(f) return ok and tostring(v) or "err" end
local function colourOf(f) local ok, c = pcall(f) if ok and c then return { c:getR(), c:getG(), c:getB() } end return { 0.5, 0.5, 0.5 } end
local optObj = colourOf(function() return core:getObjectHighlitedColor() end)
local optItem = colourOf(function() return core:getWorldItemHighlightColor() end)
local optGood = colourOf(function() return core:getGoodHighlitedColor() end)
local optBad = colourOf(function() return core:getBadHighlitedColor() end)
P.emit("option", { obj = str(function() return core:getObjectHighlitedColor() end), item = str(function() return core:getWorldItemHighlightColor() end), good = str(function() return core:getGoodHighlitedColor() end), bad = str(function() return core:getBadHighlitedColor() end) })
local function nearest(test, cx, cy, most)
	for r = 0, most do
		for dx = -r, r do
			for dy = -r, r do
				if math.max(math.abs(dx), math.abs(dy)) == r then
					local sq = getCell():getGridSquare(cx + dx, cy + dy, 0)
					if sq then
						local objects = sq:getObjects()
						for i = 0, objects:size() - 1 do if test(objects:get(i)) then return objects:get(i) end end
					end
				end
			end
		end
	end
end
local door = nearest(function(o) return instanceof(o, "IsoDoor") end, math.floor(player:getX()), math.floor(player:getY()), 40)
if not door then P.emit("done", { error = "no door" }) return end
local ds = door:getSquare()
local standX, standY = ds:getX() + 0.5, ds:getY() + 0.5
if door:getNorth() then standY = standY - 1 else standX = standX - 1 end
player:setX(standX) player:setY(standY) P.call(player, "setLx", standX) P.call(player, "setLy", standY)
P.wait(240)
local cx, cy = math.floor(standX), math.floor(standY)
local function light(sq) local ok, v = pcall(function() return sq:getLightLevel(0) end) return ok and v or -1 end
local function onScreen(px, py) return px > 150 and px < 1130 and py > 100 and py < 600 end
local candidates = {}
for ox = -5, 5 do
	for oy = -5, 5 do
		local sq = getCell():getGridSquare(cx + ox, cy + oy, 0)
		if sq and sq:isFree(false) and light(sq) > 0.3 and not (math.abs(ox) <= 1 and math.abs(oy) <= 1) then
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
P.emit("object", { candidates = #candidates, chosen = #chosen })
local SPRITES = { "appliances_refrigeration_01_0", "appliances_refrigeration_01_4", "appliances_laundry_01_6", "furniture_storage_01_12", "appliances_refrigeration_01_12", "appliances_refrigeration_01_8" }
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
-- floor items on the squares next to the player (at least a free one each), their picture places
local ITEMS = { "Base.Nails", "Base.Hammer", "Base.Plank", "Base.Bucket" }
local items = {}
local k = 0
for _, d in ipairs({ { 1, 0 }, { 0, 1 }, { -1, 0 }, { 0, -1 }, { 1, 1 }, { -1, -1 }, { 1, -1 }, { -1, 1 } }) do
	local sq = getCell():getGridSquare(cx + d[1], cy + d[2], 0)
	if k < #ITEMS and sq and sq:isFree(false) then
		k = k + 1
		local item = sq:AddWorldInventoryItem(ITEMS[k], 0.5, 0.5, 0)
		local wo = item and item:getWorldItem()
		if wo then
			local px, py = ISCoordConversion.ToScreen(sq:getX() + 0.5, sq:getY() + 0.5, 0)
			items[#items + 1] = { obj = wo, name = "i" .. k }
			P.emit("item", { name = "i" .. k, type = ITEMS[k], px = px, py = py, light = light(sq) })
		end
	end
end
local function shoot(name, case)
	P.wait(30)
	P.shot("h3_" .. name .. "_" .. case)
	P.wait(2)
end
local function rgb(c, a) return { c[1], c[2], c[3], a or 1 } end
local COLOURS = {
	{ "default" }, { "white", 1, 1, 1, 1 }, { "black", 0, 0, 0, 1 }, { "g50", 0.5, 0.5, 0.5, 1 },
	{ "optObj", unpack(rgb(optObj)) }, { "optItem", unpack(rgb(optItem)) }, { "optGood", unpack(rgb(optGood)) }, { "optBad", unpack(rgb(optBad)) },
	{ "optObj_a50", unpack(rgb(optObj, 0.5)) },
	{ "h1", 0.2, 0.8, 0.4, 1 }, { "h2", 0.7, 0.3, 0.9, 1 }, { "h3", 0.9, 0.6, 0.1, 1 }, { "h4", 0.1, 0.4, 0.9, 1 }, { "h5", 0.6, 0.6, 0.2, 1 }, { "h6", 0.3, 0.3, 0.8, 1 }, { "h7", 0.95, 0.85, 0.75, 1 },
}
local function series(m, list)
	shoot(m.name, "off")
	for _, spec in ipairs(list) do
		if spec[2] then m.obj:setHighlightColor(spec[2], spec[3], spec[4], spec[5]) end
		m.obj:setHighlighted(true, false)
		shoot(m.name, spec[1])
		m.obj:setHighlighted(false, false)
	end
	shoot(m.name, "off2")
end
P.mouse(1200, 100) P.wait(20)
for _, m in ipairs(made) do series(m, COLOURS) end
-- floor items: default, the item option colour, white, black
for _, m in ipairs(items) do series(m, { { "default" }, { "optItem", unpack(rgb(optItem)) }, { "white", 1, 1, 1, 1 }, { "black", 0, 0, 0, 1 } }) end
-- a door and a window of the scene, default and option colours
local window = nearest(function(o) return instanceof(o, "IsoWindow") end, cx, cy, 8)
local kinds = { { name = "door", obj = door }, { name = "window", obj = window } }
for _, m in ipairs(kinds) do
	if m.obj then
		local sq = m.obj:getSquare()
		P.emit("kind", { name = m.name, square = sq:getX() .. "," .. sq:getY(), sprite = str(function() return m.obj:getSpriteName() end), light = light(sq) })
		series(m, { { "default" }, { "optObj", unpack(rgb(optObj)) }, { "white", 1, 1, 1, 1 }, { "black", 0, 0, 0, 1 } })
	end
end
-- zoom 0.5: the default and option colours on every made object
for _ = 1, 2 do P.wheel(1) P.wait(10) end
P.wait(60)
local n0 = P.frame()
while P.frame() - n0 < 600 and core:getZoom(0) ~= core:getNextZoom(0, 0) do P.wait(1) end
P.wait(40)
P.emit("kind", { name = "zoom", zoom = core:getZoom(0) })
for _, m in ipairs(made) do
	shoot(m.name, "z_off")
	m.obj:setHighlightColor(0.9, 1.0, 0.0, 1.0)
	m.obj:setHighlighted(true, false)
	shoot(m.name, "z_default")
	m.obj:setHighlightColor(1, 1, 1, 1)
	shoot(m.name, "z_white")
	m.obj:setHighlightColor(0, 0, 0, 1)
	shoot(m.name, "z_black")
	m.obj:setHighlighted(false, false)
end
P.emit("done", { objects = #made, items = #items })
