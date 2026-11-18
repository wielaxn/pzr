-- context: world
-- Container highlight of the loot window, recon (task OBJ-HIGHLIGHT-2 stock pictures, 2026-11-17): stand beside the door of the start, open the loot window pinned, list its container buttons
-- and the flags of the objects. Rows `target`, `page`, `button`, `flags`, `done`. Public Lua API only.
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
local DOOR_X, DOOR_Y = door:getSquare():getX(), door:getSquare():getY()
P.emit("target", { door_square = DOOR_X .. "," .. DOOR_Y, north = tostring(door:getNorth()), start_x = player:getX(), start_y = player:getY() })
local standX, standY = DOOR_X + 0.5, DOOR_Y + 0.5
if door:getNorth() then standY = standY - 1 else standX = standX - 1 end
player:setX(standX) player:setY(standY) P.call(player, "setLx", standX) P.call(player, "setLy", standY)
P.wait(240)
local function nearby(test, most)
	local out = {}
	for dx = -most, most do
		for dy = -most, most do
			local square = getCell():getGridSquare(DOOR_X + dx, DOOR_Y + dy, 0)
			if square then
				local objects = square:getObjects()
				for i = 0, objects:size() - 1 do
					local o = objects:get(i)
					if test(o) then out[#out + 1] = { o = o, d = math.abs(dx) + math.abs(dy) } end
				end
			end
		end
	end
	return out
end
local boxes = nearby(function(o) return o:getContainerCount() > 0 and not instanceof(o, "IsoWorldInventoryObject") end, 6)
for _, b in ipairs(boxes) do
	local o = b.o
	P.emit("target", { kind = "container", square = o:getSquare():getX() .. "," .. o:getSquare():getY(), d = b.d, sprite = tostring(o:getSpriteName()), type = tostring(o:getContainer() and o:getContainer():getType()), n = o:getContainerCount() })
end
P.emit("target", { player = string.format("%.2f,%.2f,%.2f", player:getX(), player:getY(), player:getZ()), hour = getGameTime():getTimeOfDay(), zoom = core:getZoom(0),
	outline_option = tostring(core:getOptionDoContainerOutline()), objcol = tostring(core:getObjectHighlitedColor()), wcol = tostring(core:getWorldItemHighlightColor()) })
local loot = getPlayerLoot(0)
loot:setVisible(true)
loot:setPinned()
loot:refreshBackpacks()
P.wait(30)
P.emit("page", { x = loot:getX(), y = loot:getY(), w = loot:getWidth(), h = loot:getHeight(), collapsed = tostring(loot.isCollapsed), n = loot.backpacks and #loot.backpacks or -1 })
for i, b in ipairs(loot.backpacks or {}) do
	local inv = b.inventory
	P.emit("button", { i = i, x = b:getAbsoluteX(), y = b:getAbsoluteY(), w = b:getWidth(), h = b:getHeight(), type = tostring(inv and inv:getType()),
		parent = tostring(inv and inv:getParent() ~= nil and inv:getParent():getSpriteName() or "none") })
end
local keys = {}
for k, v in pairs(loot) do if type(v) ~= "function" then keys[#keys + 1] = tostring(k) end end
table.sort(keys)
P.emit("page_keys", { keys = table.concat(keys, ",") })
P.shot("recon")
P.emit("done", {})
