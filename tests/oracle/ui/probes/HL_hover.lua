-- context: world
-- Hover highlight (owner task CONTAINER-HITBOX add-on, 2026-11-17): what the stock draws on the object under the pointer. The player is put beside the nearest door of the
-- start's surroundings; at zoom 1 and 0.5 the pointer is put on a container, the door, a window, a floor item and on nothing near, a picture is taken for each (shots
-- `hl_<zoom>_<case>`), and the rows `hl` say the pointer's place, the object the picker names there and the highlight flags the objects answer. Public Lua API only; no
-- key is pressed.
local core = getCore()
local function settle()
	local n0 = P.frame()
	while P.frame() - n0 < 600 and core:getZoom(0) ~= core:getNextZoom(0, 0) do P.wait(1) end
	P.wait(40)
end
local player = getSpecificPlayer(0)
local ui = UIManager.getUI()
for i = 0, ui:size() - 1 do
	local t = ui:get(i):getTable()
	if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
end
P.wait(60)
-- the nearest object of the floor the test accepts, looking outward from a place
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
-- the object of the floor within `most` squares whose picture's pointer place lies on the visible screen, nearest to the middle of the screen
local function visible(test, cx, cy, most, dx, dy, h)
	local best, bestD
	for ox = -most, most do
		for oy = -most, most do
			local sq = getCell():getGridSquare(cx + ox, cy + oy, 0)
			if sq then
				local objects = sq:getObjects()
				for i = 0, objects:size() - 1 do
					local o = objects:get(i)
					if test(o) then
						local px, py = ISCoordConversion.ToScreen(sq:getX() + dx(o), sq:getY() + dy(o), h)
						local d = math.abs(px - 640) + math.abs(py - 330)
						if px > 260 and px < 1000 and py > 90 and py < 560 and math.abs(px - 640) + math.abs(py - 360) > 60 and (not bestD or d < bestD) then best, bestD = o, d end
					end
				end
			end
		end
	end
	return best
end
local function isDoor(o) return instanceof(o, "IsoDoor") end
local function isWindow(o) return instanceof(o, "IsoWindow") end
local function isBox(o) return o:getContainerCount() > 0 end
local startX, startY = math.floor(player:getX()), math.floor(player:getY())
P.emit("start", { x = player:getX(), y = player:getY(), z = player:getZ() })
local door = nearest(isDoor, startX, startY, 40)
if not door then P.emit("done", { error = "no door within 40 squares of the start" }) return end
local ds = door:getSquare()
local standX, standY = ds:getX() + 0.5, ds:getY() + 0.5
if door:getNorth() then standY = standY - 1 else standX = standX - 1 end
player:setX(standX) player:setY(standY) P.call(player, "setLx", standX) P.call(player, "setLy", standY)
P.wait(240)
local cx, cy = math.floor(standX), math.floor(standY)
local function half(_) return 0.5 end
local function edgeX(o) return (o.getNorth and o:getNorth()) and 0.5 or 0.0 end
local function edgeY(o) return (o.getNorth and o:getNorth()) and 0.0 or 0.5 end
local function notFloor(o) return isBox(o) and not instanceof(o, "IsoWorldInventoryObject") end
local box = visible(notFloor, cx, cy, 6, half, half, 0.3)
local window = visible(isWindow, cx, cy, 6, edgeX, edgeY, 0.5)
local sq = getCell():getGridSquare(cx, cy - 1, 0) or getCell():getGridSquare(cx - 1, cy, 0)
if sq then
	for i = sq:getWorldObjects():size() - 1, 0, -1 do sq:getWorldObjects():get(i):removeFromWorld() end
	sq:AddWorldInventoryItem("Base.Nails", 0.5, 0.5, 0)
end
-- the picker answers a click object that holds the tile in a field
local function tileOf(picked)
	if picked and not instanceof(picked, "IsoObject") then
		local ok, tile = pcall(function() return picked.tile end)
		return ok and tile or nil
	end
	return picked
end
local function flags(o)
	if not o then return "nil" end
	local out = {}
	for _, name in ipairs({ "isHighlighted", "isOutlineHighlight", "isOutlineHlAttached", "getHighlightColor", "getOutlineHighlightCol" }) do
		local ok, v = pcall(function() return o[name](o) end)
		out[#out + 1] = name .. "=" .. (ok and tostring(v) or "err")
	end
	return table.concat(out, ",")
end
local function kind(o)
	if not o then return "nothing" end
	if instanceof(o, "IsoWindow") then return "window" end
	if instanceof(o, "IsoDoor") then return "door" end
	if o:getContainerCount() > 0 then return "container" end
	return "other:" .. tostring(o:getSpriteName())
end
local function point(o, dx, dy, h)
	return ISCoordConversion.ToScreen(o:getSquare():getX() + dx, o:getSquare():getY() + dy, o:getSquare():getZ() + h)
end
local clicked = {}
Events.OnObjectLeftMouseButtonDown.Add(function(o, x, y) clicked[#clicked + 1] = { kind = kind(tileOf(o)), square = o and o.getSquare and o:getSquare() and (o:getSquare():getX() .. "," .. o:getSquare():getY()) or "" } end)
local function hover(zoomTag, case, x, y, target)
	-- a real approach: the pointer comes from a few pixels away and rests
	P.mouse(math.floor(x) - 9, math.floor(y) - 7)
	P.wait(10)
	P.mouse(math.floor(x), math.floor(y))
	P.wait(40)
	local ok, picked = pcall(function() return tileOf(IsoObjectPicker.Instance:ContextPick(math.floor(x), math.floor(y))) end)
	P.emit("hl", { zoom = zoomTag, case = case, x = x, y = y, picked = ok and kind(picked) or "error", picked_flags = ok and flags(picked) or "error", target_flags = flags(target),
		target_square = target and (target:getSquare():getX() .. "," .. target:getSquare():getY()) or "", zoom_now = core:getZoom(0) })
	P.shot("hl_" .. zoomTag .. "_" .. case)
end
local function round(zoomTag)
	if box then local bx, by = point(box, 0.5, 0.5, 0.3) hover(zoomTag, "container", bx, by, box) end
	local dx, dy = point(door, door:getNorth() and 0.5 or 0.0, door:getNorth() and 0.0 or 0.5, 0.5)
	hover(zoomTag, "door", dx, dy, door)
	if window then
		local wx, wy
		if window:getNorth() then wx, wy = point(window, 0.5, 0.0, 0.5) else wx, wy = point(window, 0.0, 0.5, 0.5) end
		hover(zoomTag, "window", wx, wy, window)
	end
	if sq then local fx, fy = ISCoordConversion.ToScreen(sq:getX() + 0.5, sq:getY() + 0.5, 0) hover(zoomTag, "floor_item", fx, fy, nil) end
	hover(zoomTag, "nothing", 1000, 120, nil)
end
P.mouse(1000, 120) P.wait(30)
round("z100")
for _ = 1, 2 do P.wheel(1) P.wait(10) end
P.wait(60)
settle()
round("z050")
-- the pick the pointer really gets: a left click on each object (the object events name it)
local function clickAt(case, target, dx, dy, h)
	if not target then return end
	local x, y = point(target, dx, dy, h)
	clicked = {}
	P.mouse(math.floor(x), math.floor(y)) P.wait(20)
	P.click(1) P.wait(30)
	P.emit("click", { case = case, x = x, y = y, events = clicked })
	P.shot("hl_click_" .. case)
end
clickAt("container", box, 0.5, 0.5, 0.3)
clickAt("door", door, door:getNorth() and 0.5 or 0.0, door:getNorth() and 0.0 or 0.5, 0.5)
if window then clickAt("window", window, window:getNorth() and 0.5 or 0.0, window:getNorth() and 0.0 or 0.5, 0.5) end
-- the highlight the Lua can ask for (the loot pane does when the pointer is on a container button): the object's own flag set, the pointer away from everything
local function lit(zoomTag, case, target)
	if not target then return end
	P.mouse(1000, 120) P.wait(10)
	target:setHighlighted(true, false)
	P.wait(40)
	P.shot("hl_set_" .. zoomTag .. "_" .. case)
	P.emit("hl_set", { zoom = zoomTag, case = case, flags = flags(target) })
	target:setHighlighted(false, false)
	P.wait(20)
end
local function lights(zoomTag)
	P.shot("hl_set_" .. zoomTag .. "_off")
	lit(zoomTag, "container", box)
	lit(zoomTag, "door", door)
	lit(zoomTag, "window", window)
end
lights("z050")
for _ = 1, 2 do P.wheel(-1) P.wait(10) end
P.wait(60)
settle()
lights("z100")
P.emit("done", { box = box and (box:getSquare():getX() .. "," .. box:getSquare():getY()) or "none", window = window and (window:getSquare():getX() .. "," .. window:getSquare():getY()) or "none" })
