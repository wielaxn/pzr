-- context: world
-- Object outline, the colour the stock draws for a colour set with setOutlineHighlightCol, and the effect of the attached flag (task OBJ-HIGHLIGHT-2, harness author, 2026-11-17).
-- The character stands beside the nearest door of the start; the door's outline flag is set by hand (a door is no container, the loot window does not touch it), one colour at a time, one picture
-- each (`oc_<index>`), and the same door and the nearest window with the attached flag off and on (`oa_door_<off|on>`, `oa_window_<off|on>`). Rows `target`, `colour` (index, r, g, b, a as set), `done`.
-- Public Lua API only.
local core = getCore()
local player = getSpecificPlayer(0)
local ui = UIManager.getUI()
for i = 0, ui:size() - 1 do
	local t = ui:get(i):getTable()
	if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
end
P.wait(60)
local function find(kind, cx, cy, most)
	for r = 0, most do
		for dx = -r, r do
			for dy = -r, r do
				if math.max(math.abs(dx), math.abs(dy)) == r then
					local sq = getCell():getGridSquare(cx + dx, cy + dy, 0)
					if sq then
						local objects = sq:getObjects()
						for i = 0, objects:size() - 1 do if instanceof(objects:get(i), kind) then return objects:get(i) end end
					end
				end
			end
		end
	end
end
local door = find("IsoDoor", math.floor(player:getX()), math.floor(player:getY()), 40)
if not door then P.emit("done", { error = "no door near the start" }) return end
local DX, DY = door:getSquare():getX(), door:getSquare():getY()
local function standAt(x, y)
	player:setX(x) player:setY(y) P.call(player, "setLx", x) P.call(player, "setLy", y)
end
local standX, standY = DX + 0.5, DY + 0.5
if door:getNorth() then standY = standY + 1 else standX = standX + 1 end
standAt(standX, standY)
getGameTime():setTimeOfDay(12.0)
getPlayerLoot(0):setVisible(false)
P.wait(300)
P.emit("target", { door = DX .. "," .. DY, north = tostring(door:getNorth()), sprite = tostring(door:getSpriteName()), start = string.format("%.1f,%.1f", player:getX(), player:getY()) })
P.mouse(1200, 600) P.wait(20)

local function outline(o, on, attached, r, g, b, a)
	o:setOutlineHighlightCol(0, r, g, b, a)
	o:setOutlineHighlight(0, on)
	o:setOutlineHlAttached(0, attached)
end
local colours = {
	{ 0, 0, 0, 1 }, { 1, 1, 1, 1 }, { 0.25, 0.25, 0.25, 1 }, { 0.5, 0.5, 0.5, 1 }, { 0.75, 0.75, 0.75, 1 },
	{ 1, 0, 0, 1 }, { 0, 1, 0, 1 }, { 0, 0, 1, 1 }, { 0.5, 0, 0, 1 }, { 0, 0.5, 0, 1 }, { 0, 0, 0.5, 1 },
	{ 1, 1, 0, 1 }, { 0, 1, 1, 1 }, { 1, 0, 1, 1 }, { 0.5, 1, 1, 1 }, { 0.98, 0.56, 0.11, 1 }, { 0.9, 1, 0, 1 },
	{ 0.2, 0.4, 0.6, 1 }, { 0.8, 0.2, 0.1, 1 },
	{ 1, 1, 1, 0.5 }, { 1, 0, 0, 0.5 }, { 0.98, 0.56, 0.11, 0.5 }, { 1, 1, 1, 0.25 },
}
P.shot("oc_off")
for i, c in ipairs(colours) do
	outline(door, true, false, c[1], c[2], c[3], c[4])
	P.wait(12)
	P.emit("colour", { i = i, r = c[1], g = c[2], b = c[3], a = c[4], packed = door:getOutlineHighlightCol(0) })
	P.shot(string.format("oc_%02d", i))
end
outline(door, false, false, 1, 1, 1, 1)

-- the attached flag, on the door and on the nearest window (white outline)
local window = find("IsoWindow", DX, DY, 20)
local function pair(tag, o)
	outline(o, true, false, 1, 1, 1, 1)
	P.wait(15)
	P.shot("oa_" .. tag .. "_off")
	outline(o, true, true, 1, 1, 1, 1)
	P.wait(15)
	P.shot("oa_" .. tag .. "_on")
	outline(o, false, false, 1, 1, 1, 1)
	P.wait(10)
	P.shot("oa_" .. tag .. "_none")
end
pair("door", door)
if window then
	local ws = window:getSquare()
	P.emit("target", { window = ws:getX() .. "," .. ws:getY(), sprite = tostring(window:getSpriteName()), north = tostring(window:getNorth()),
		curtain = tostring(window.HasCurtains and window:HasCurtains() or "?") })
	standAt(ws:getX() + 1.5, ws:getY() + 1.5)
	P.wait(240)
	pair("window", window)
end
P.emit("done", {})
