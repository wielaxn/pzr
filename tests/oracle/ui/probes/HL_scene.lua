-- context: world
-- Object highlight, the scene of our window harness (task OBJ-HIGHLIGHT, 2026-11-17): the character stands beside the door of the square 10771, 10269 as tools/parity/client_window/object_highlight_window.py does, and the
-- door, the nearest window, the nearest container and a hammer laid on the square east of the character are highlighted one at a time with the default colour and the option colour, at zoom 1 and 0.5, a picture
-- of each with the flag and one without. Shots `hs_<zoom>_<kind>_<off|default|option>`; rows `target`, `done`. Public Lua API only.
local core = getCore()
local player = getSpecificPlayer(0)
local ui = UIManager.getUI()
for i = 0, ui:size() - 1 do
	local t = ui:get(i):getTable()
	if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
end
P.wait(60)
local function doorAt(x, y)
	local square = getCell():getGridSquare(x, y, 0)
	if not square then return nil end
	local objects = square:getObjects()
	for i = 0, objects:size() - 1 do if instanceof(objects:get(i), "IsoDoor") then return objects:get(i) end end
end
-- the stock starts the character at a place of its own choosing: the nearest door of the start's surroundings is the scene's door, the harness of our window stands beside the same door
local function nearestDoor(cx, cy, most)
	for r = 0, most do
		for dx = -r, r do
			for dy = -r, r do
				if math.max(math.abs(dx), math.abs(dy)) == r then
					local o = doorAt(cx + dx, cy + dy)
					if o then return o end
				end
			end
		end
	end
end
local door = nearestDoor(math.floor(player:getX()), math.floor(player:getY()), 40)
if not door then P.emit("done", { error = "no door near the start" }) return end
local DOOR_X, DOOR_Y = door:getSquare():getX(), door:getSquare():getY()
P.emit("target", { door_square = DOOR_X .. "," .. DOOR_Y, north = tostring(door:getNorth()), start_x = player:getX(), start_y = player:getY() })
local standX, standY = DOOR_X + 0.5, DOOR_Y + 0.5
if door:getNorth() then standY = standY - 1 else standX = standX - 1 end
player:setX(standX) player:setY(standY) P.call(player, "setLx", standX) P.call(player, "setLy", standY)
P.wait(240)
local function findNear(test)
	for r = 0, 12 do
		for dx = -r, r do
			for dy = -r, r do
				if math.max(math.abs(dx), math.abs(dy)) == r then
					local square = getCell():getGridSquare(DOOR_X + dx, DOOR_Y + dy, 0)
					if square then
						local objects = square:getObjects()
						for i = 0, objects:size() - 1 do if test(objects:get(i)) then return objects:get(i) end end
					end
				end
			end
		end
	end
end
local window = findNear(function(o) return instanceof(o, "IsoWindow") end)
local box = findNear(function(o) return o:getContainerCount() > 0 and not instanceof(o, "IsoWorldInventoryObject") end)
local itemSquare = getCell():getGridSquare(math.floor(player:getX()) + 1, math.floor(player:getY()), 0)
local item = itemSquare and itemSquare:AddWorldInventoryItem("Base.Hammer", 0.5, 0.5, 0)
local itemObject = item and item:getWorldItem()
local targets = { { "door", door }, { "window", window }, { "box", box }, { "item", itemObject } }
for _, t in ipairs(targets) do
	local o = t[2]
	if o then P.emit("target", { kind = t[1], square = o:getSquare():getX() .. "," .. o:getSquare():getY(), sprite = tostring(o.getSpriteName and o:getSpriteName() or "item") }) end
end
local option = core:getObjectHighlitedColor()
local function shoot(tag, kind, case)
	P.wait(40)
	P.shot("hs_" .. tag .. "_" .. kind .. "_" .. case)
	P.wait(4)
end
local function round(tag)
	for _, t in ipairs(targets) do
		local kind, o = t[1], t[2]
		if o then
			o:setHighlighted(false, false)
			shoot(tag, kind, "off")
			o:setHighlightColor(0.9, 1.0, 0.0, 1.0)
			o:setHighlighted(true, false)
			shoot(tag, kind, "default")
			o:setHighlightColor(option:getR(), option:getG(), option:getB(), 1.0)
			shoot(tag, kind, "option")
			o:setHighlighted(false, false)
		end
	end
end
P.mouse(1200, 100) P.wait(20)
round("z100")
for _ = 1, 2 do P.wheel(1) P.wait(10) end
P.wait(60)
local n0 = P.frame()
while P.frame() - n0 < 600 and core:getZoom(0) ~= core:getNextZoom(0, 0) do P.wait(1) end
P.wait(40)
P.emit("target", { zoom = core:getZoom(0) })
round("z050")
P.emit("done", { targets = #targets })
