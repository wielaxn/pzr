-- context: world
-- Object highlight tint (task OBJ-HIGHLIGHT, 2026-11-17): what the stock draws on an object whose highlight flag the Lua sets, per kind of object, per highlight colour, lit and dark, and what the
-- flags answer over time. The player is put beside the nearest door (the same place as HL_hover). For each target a baseline picture, then the flag set with a series of colours (a picture each),
-- the outline flags, and a pointer rest on a confirmed pick pixel. Rows: `target` (what and where), `flags` (answers over frames), `pick` (click grid), `done`. Public Lua API only; the world is not changed
-- but for one floor item added on a square. Shots `ht_<kind>_<case>`.
local core = getCore()
local player = getSpecificPlayer(0)
local ui = UIManager.getUI()
for i = 0, ui:size() - 1 do
	local t = ui:get(i):getTable()
	if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
end
P.wait(60)
local function isDoor(o) return instanceof(o, "IsoDoor") end
local function nearestDoor(cx, cy, most)
	for r = 0, most do
		for dx = -r, r do
			for dy = -r, r do
				if math.max(math.abs(dx), math.abs(dy)) == r then
					local sq = getCell():getGridSquare(cx + dx, cy + dy, 0)
					if sq then
						local objects = sq:getObjects()
						for i = 0, objects:size() - 1 do if isDoor(objects:get(i)) then return objects:get(i) end end
					end
				end
			end
		end
	end
end
local startX, startY = math.floor(player:getX()), math.floor(player:getY())
local door = nearestDoor(startX, startY, 40)
if not door then P.emit("done", { error = "no door" }) return end
local ds = door:getSquare()
local standX, standY = ds:getX() + 0.5, ds:getY() + 0.5
if door:getNorth() then standY = standY - 1 else standX = standX - 1 end
player:setX(standX) player:setY(standY) P.call(player, "setLx", standX) P.call(player, "setLy", standY)
P.wait(240)
local cx, cy = math.floor(standX), math.floor(standY)

local function spriteOf(o) local ok, n = pcall(function() return o:getSpriteName() end) return ok and tostring(n) or "?" end
local function isFloorItem(o) return instanceof(o, "IsoWorldInventoryObject") end
local function isBox(o) return o:getContainerCount() > 0 and not isFloorItem(o) end
local function isWindow(o) return instanceof(o, "IsoWindow") end
local function isPlain(o)
	local name = spriteOf(o)
	if isBox(o) or isDoor(o) or isWindow(o) or isFloorItem(o) then return false end
	return name:find("^fixtures_") ~= nil or name:find("^furniture_") ~= nil or name:find("^appliances_") ~= nil
end
local function seen(sq) local ok, v = pcall(function() return sq:isCouldSee(0) end) return ok and v end
local function onScreen(px, py) return px > 150 and px < 1130 and py > 60 and py < 620 end
local function search(test, wantSeen, most)
	local best, bestD
	for ox = -most, most do
		for oy = -most, most do
			local sq = getCell():getGridSquare(cx + ox, cy + oy, 0)
			if sq and seen(sq) == wantSeen then
				local objects = sq:getObjects()
				for i = 0, objects:size() - 1 do
					local o = objects:get(i)
					if test(o) then
						local px, py = ISCoordConversion.ToScreen(sq:getX() + 0.5, sq:getY() + 0.5, 0.4)
						local d = ox * ox + oy * oy
						if onScreen(px, py) and (not bestD or d < bestD) then best, bestD = o, d end
					end
				end
			end
		end
	end
	return best
end
-- the floor item on a lit square close to the player
local itemSq
for ox = -3, 3 do
	for oy = -3, 3 do
		local sq = getCell():getGridSquare(cx + ox, cy + oy, 0)
		if not itemSq and sq and seen(sq) and sq:isFree(false) and not (ox == 0 and oy == 0) then itemSq = sq end
	end
end
local item = itemSq and itemSq:AddWorldInventoryItem("Base.Nails", 0.5, 0.5, 0)
local itemObject = item and item:getWorldItem()
local targets = {
	{ kind = "door", obj = door, h = 0.5, ex = door:getNorth() and 0.5 or 0, ey = door:getNorth() and 0 or 0.5 },
	{ kind = "box", obj = search(isBox, true, 6), h = 0.4 },
	{ kind = "window", obj = search(isWindow, true, 6), h = 0.6 },
	{ kind = "plain", obj = search(isPlain, true, 6), h = 0.4 },
	{ kind = "item", obj = itemObject, h = 0.1 },
	{ kind = "darkbox", obj = search(isBox, false, 9), h = 0.4 },
	{ kind = "darkplain", obj = search(isPlain, false, 9), h = 0.4 },
}
local function squareOf(o) return o:getSquare() end
local function pointOf(t)
	local sq = squareOf(t.obj)
	local ox, oy = t.ex or 0.5, t.ey or 0.5
	return ISCoordConversion.ToScreen(sq:getX() + ox, sq:getY() + oy, sq:getZ() + t.h)
end
local function lightOf(sq) local ok, v = pcall(function() return sq:getLightLevel(0) end) return ok and v or -1 end
for _, t in ipairs(targets) do
	if t.obj then
		local sq = squareOf(t.obj)
		local px, py = pointOf(t)
		t.px, t.py = px, py
		P.emit("target", { kind = t.kind, sprite = spriteOf(t.obj), square = sq:getX() .. "," .. sq:getY(), px = px, py = py, light = lightOf(sq), seen = seen(sq),
			class = tostring(t.obj:getObjectName()) })
	else
		P.emit("target", { kind = t.kind, none = true })
	end
end

local function readNumber(o, name, ...)
	local args = { ... }
	local ok, v = pcall(function() return o[name](o, unpack(args)) end)
	return ok and tostring(v) or "err"
end
local function flagRow(o)
	return table.concat({ "isHighlighted=" .. readNumber(o, "isHighlighted"), "isHighlighted0=" .. readNumber(o, "isHighlighted", 0), "isHighlighted1=" .. readNumber(o, "isHighlighted", 1),
		"color=" .. readNumber(o, "getHighlightColor"), "color0=" .. readNumber(o, "getHighlightColor", 0), "outline=" .. readNumber(o, "isOutlineHighlight"), "outline0=" .. readNumber(o, "isOutlineHighlight", 0),
		"attached=" .. readNumber(o, "isOutlineHlAttached"), "attached0=" .. readNumber(o, "isOutlineHlAttached", 0), "outCol0=" .. readNumber(o, "getOutlineHighlightCol", 0), "outCol=" .. readNumber(o, "getOutlineHighlightCol") }, ",")
end
local function setColour(o, r, g, b, a) local ok, e = pcall(function() o:setHighlightColor(r, g, b, a) end) if not ok then P.emit("error", { call = "setHighlightColor", msg = tostring(e) }) end end

-- how long a flag lasts: set once with the render-once argument true and false, read it for 8 frames; the player-index forms
local function lifetime(t)
	local o = t.obj
	if not o then return end
	local series = {}
	o:setHighlighted(true, true)
	for f = 0, 7 do series[#series + 1] = readNumber(o, "isHighlighted") P.wait(1) end
	P.emit("flags", { kind = t.kind, case = "renderOnce_true", series = table.concat(series, " ") })
	series = {}
	o:setHighlighted(true, false)
	for f = 0, 7 do series[#series + 1] = readNumber(o, "isHighlighted") P.wait(1) end
	P.emit("flags", { kind = t.kind, case = "renderOnce_false", series = table.concat(series, " "), row = flagRow(o) })
	o:setHighlighted(false, false)
	P.wait(2)
	P.emit("flags", { kind = t.kind, case = "after_off", row = flagRow(o) })
	o:setHighlighted(0, true, false)
	P.wait(2)
	P.emit("flags", { kind = t.kind, case = "player0_on", row = flagRow(o) })
	o:setHighlighted(0, false, false)
	o:setHighlighted(1, true, false)
	P.wait(2)
	P.emit("flags", { kind = t.kind, case = "player1_on", row = flagRow(o) })
	o:setHighlighted(1, false, false)
	o:setHighlighted(false, false)
	P.wait(5)
end
P.mouse(1200, 100) P.wait(20)
local COLOURS = {
	{ "default" },
	{ "white", 1, 1, 1, 1 },
	{ "black", 0, 0, 0, 1 },
	{ "red", 1, 0, 0, 1 },
	{ "green", 0, 1, 0, 1 },
	{ "blue", 0, 0, 1, 1 },
	{ "half_white", 1, 1, 1, 0.5 },
	{ "half_red", 1, 0, 0, 0.5 },
	{ "grey_half", 0.5, 0.5, 0.5, 1 },
}
local function shoot(kind, case)
	P.wait(40)
	P.shot("ht_" .. kind .. "_" .. case)
	P.wait(4)
end
local function tint(t)
	local o = t.obj
	if not o then return end
	shoot(t.kind, "off")
	for _, spec in ipairs(COLOURS) do
		if spec[2] then setColour(o, spec[2], spec[3], spec[4], spec[5]) end
		o:setHighlighted(true, false)
		shoot(t.kind, spec[1])
		P.emit("flags", { kind = t.kind, case = "colour_" .. spec[1], row = flagRow(o) })
		o:setHighlighted(false, false)
	end
	setColour(o, 0.9, 1.0, 0.0, 1.0)
	-- the outline flags
	o:setOutlineHighlight(true)
	shoot(t.kind, "outline_default")
	P.emit("flags", { kind = t.kind, case = "outline_default", row = flagRow(o) })
	pcall(function() o:setOutlineHighlightCol(1, 0, 0, 1) end)
	shoot(t.kind, "outline_red")
	pcall(function() o:setOutlineHlAttached(true) end)
	shoot(t.kind, "outline_red_attached")
	P.emit("flags", { kind = t.kind, case = "outline_attached", row = flagRow(o) })
	o:setOutlineHighlight(false)
	pcall(function() o:setOutlineHlAttached(false) end)
	shoot(t.kind, "off2")
end
-- a click grid around the target's point: which pixels name the target
local clickedObject = nil
Events.OnObjectLeftMouseButtonDown.Add(function(o) clickedObject = o end)
local function tileOf(picked)
	if picked and not instanceof(picked, "IsoObject") then
		local ok, tile = pcall(function() return picked.tile end)
		return ok and tile or nil
	end
	return picked
end
local function pickGrid(t)
	local o = t.obj
	if not o or not t.px then return nil end
	local hits, first = {}, nil
	for dy = -24, 24, 8 do
		for dx = -24, 24, 8 do
			local x, y = math.floor(t.px) + dx, math.floor(t.py) + dy
			clickedObject = nil
			P.mouse(x, y) P.wait(3)
			P.click(1) P.wait(4)
			local picked = tileOf(clickedObject)
			if picked and picked == o then hits[#hits + 1] = x .. "," .. y if not first and dx == 0 and dy == 0 then first = { x, y } end if not first then first = { x, y } end end
		end
	end
	P.emit("pick", { kind = t.kind, centre = math.floor(t.px) .. "," .. math.floor(t.py), hits = table.concat(hits, " ") })
	return first
end
local function hoverAt(t, first)
	if not first then return end
	P.mouse(first[1] - 9, first[2] - 7) P.wait(10)
	P.mouse(first[1], first[2])
	shoot(t.kind, "hover")
	P.emit("flags", { kind = t.kind, case = "hover", x = first[1], y = first[2], row = flagRow(t.obj) })
	P.mouse(1200, 100) P.wait(20)
end
for _, t in ipairs(targets) do
	if t.obj then
		lifetime(t)
		tint(t)
		hoverAt(t, pickGrid(t))
	end
end
P.emit("done", { targets = #targets })
