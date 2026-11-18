-- context: world
-- Container highlight of the loot window, stock pictures (task OBJ-HIGHLIGHT-2, harness author, 2026-11-17): is there an outline round the selected container, and of which colour and width?
-- The probe finds a room whose container has a free square on both sides, opens the loot window (pinned), and with the REAL pointer (xdotool via the runner) selects the container's button,
-- hovers it, and takes pictures. Cases per round: none (the floor selected, no hover), sel (the container selected, outline option on), sel_no (option off, selected again), hover (the floor
-- selected, pointer on the container's button). Every picture twice (`a`, `b`: the noise floor). Rows `scene`, `flags`, `round`, `done`. Public Lua API only.
-- Shots `hp_<round>_<case>_<a|b>`; a round is `A_z100` (the character behind the container: smaller x+y), `B_z100` (in front), then `A_z050`, `A_z025`, `A_z200`; `fog_*`, `door_*`, `window_*`.
local core = getCore()
local player = getSpecificPlayer(0)
local ui = UIManager.getUI()
for i = 0, ui:size() - 1 do
	local t = ui:get(i):getTable()
	if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
end
P.wait(60)

local TYPE_RANK = { wardrobe = 1, fridge = 2, dresser = 3, counter = 4, shelves = 5, crate = 6, sidetable = 7, bin = 8 }
local function isFree(sq) local ok, v = pcall(function() return sq:isFree(false) end) return ok and v end
local function roomOf(sq) local ok, v = pcall(function() return sq:getRoom() end) return ok and v or nil end

local function sceneSearch(cx, cy, radius)
	local best
	for dx = -radius, radius do
		for dy = -radius, radius do
			local sq = getCell():getGridSquare(cx + dx, cy + dy, 0)
			if sq then
				local objects = sq:getObjects()
				for i = 0, objects:size() - 1 do
					local o = objects:get(i)
					if o:getContainerCount() > 0 and not instanceof(o, "IsoWorldInventoryObject") and not instanceof(o, "BaseVehicle") then
						local ctype = tostring(o:getContainer():getType())
						local x, y = sq:getX(), sq:getY()
						local room = roomOf(sq)
						local function pick(list)
							for _, p in ipairs(list) do
								local s = getCell():getGridSquare(p[1], p[2], 0)
								if s and isFree(s) and roomOf(s) == room then return s end
							end
						end
						local a = pick({ { x, y - 1 }, { x - 1, y } })
						local b = pick({ { x, y + 1 }, { x + 1, y } })
						if a and b and room then
							local score = (TYPE_RANK[ctype] or 9) * 1000 + math.abs(dx) + math.abs(dy)
							if not best or score < best.score then best = { score = score, o = o, a = a, b = b, ctype = ctype, sq = sq } end
						end
					end
				end
			end
		end
	end
	return best
end

local best = sceneSearch(math.floor(player:getX()), math.floor(player:getY()), 16)
if not best then P.emit("done", { error = "no container scene near the start" }) return end
local T = best.o
local TX, TY = best.sq:getX(), best.sq:getY()
P.emit("scene", { start = string.format("%.1f,%.1f", player:getX(), player:getY()), container = TX .. "," .. TY, ctype = best.ctype, sprite = tostring(T:getSpriteName()),
	a = best.a:getX() .. "," .. best.a:getY(), b = best.b:getX() .. "," .. best.b:getY(), objcol = tostring(core:getObjectHighlitedColor()), wcol = tostring(core:getWorldItemHighlightColor()),
	outline_option = tostring(core:getOptionDoContainerOutline()) })

local loot = getPlayerLoot(0)
local function standAt(x, y)
	player:setX(x) player:setY(y) P.call(player, "setLx", x) P.call(player, "setLy", y)
end
local function stand(sq) standAt(sq:getX() + 0.5, sq:getY() + 0.5) end
-- 0.75 of the way from the container's centre to the free square's centre: the character's body then covers the outline's straight side (A2 behind, B2 in front)
local function standNear(sq)
	local cx, cy = TX + 0.5, TY + 0.5
	standAt(cx + 0.75 * (sq:getX() + 0.5 - cx), cy + 0.75 * (sq:getY() + 0.5 - cy))
end
stand(best.a)
getGameTime():setTimeOfDay(12.0)
P.wait(400)
loot:setVisible(true)
loot:setPinned()
loot:refreshBackpacks()
P.wait(60)

local function buttonOf(object)
	for _, b in ipairs(loot.backpacks or {}) do
		local inv = b.inventory
		if inv and inv:getParent() == object then return b end
	end
end
local function floorButton()
	for _, b in ipairs(loot.backpacks or {}) do
		if b.inventory and tostring(b.inventory:getType()) == "floor" then return b end
	end
end
local function centre(b) return b:getAbsoluteX() + b:getWidth() / 2, b:getAbsoluteY() + b:getHeight() / 2 end
local PARK_X, PARK_Y = 1200, 600
local function park() P.mouse(PARK_X, PARK_Y) P.wait(15) end
local function press(b)
	local x, y = centre(b)
	P.mouse(x, y) P.wait(10)
	P.click(1) P.wait(10)
end
-- a pane rebuilds its buttons when the selection changes: take the button afresh, press it, check the selection, up to three times
local function selected() return loot.inventory and loot.inventory:getParent() == T end
local function choose(wantBox)
	for _ = 1, 3 do
		local b = wantBox and buttonOf(T) or floorButton()
		if b then press(b) end
		park()
		P.wait(10)
		if (selected() and true or false) == wantBox then return true end
	end
	P.emit("round", { choose_failed = tostring(wantBox) })
	return false
end
local function flags(tag, case)
	local col = T:getHighlightColor(0)
	P.emit("flags", { round = tag, case = case, highlighted = tostring(T:isHighlighted(0)), colour = tostring(col), outline = tostring(T:isOutlineHighlight(0)),
		attached = tostring(T:isOutlineHlAttached(0)), outline_col = T:getOutlineHighlightCol(0), highlighted_p1 = tostring(T:isHighlighted(1)),
		selected = tostring(loot.inventory and loot.inventory:getParent() == T), zoom = core:getZoom(0), container_screen = string.format("%.1f,%.1f",
		ISCoordConversion.ToScreen(TX + 0.5, TY + 0.5, 0)) })
end
local function twice(tag, case)
	P.wait(20)
	flags(tag, case)
	P.shot("hp_" .. tag .. "_" .. case .. "_a")
	P.wait(6)
	P.shot("hp_" .. tag .. "_" .. case .. "_b")
	P.wait(4)
end
local function round(tag)
	if not buttonOf(T) or not floorButton() then P.emit("round", { tag = tag, error = "no button" }) return end
	core:setOptionDoContainerOutline(true)
	-- none: the floor selected, the pointer parked
	choose(false)
	twice(tag, "none")
	-- sel: the container selected with a real click, outline option on, pointer parked away from every button
	choose(true)
	twice(tag, "sel")
	-- sel_no: the outline option off; reselect (the pane only clears flags when the selection changes)
	core:setOptionDoContainerOutline(false)
	choose(false)
	choose(true)
	twice(tag, "sel_no")
	core:setOptionDoContainerOutline(true)
	-- hover: the floor selected, the pointer rests on the container's button (outline option on)
	choose(false)
	local x, y = centre(buttonOf(T))
	P.mouse(x, y) P.wait(25)
	twice(tag, "hover")
	choose(false)
	twice(tag, "end_none")
end
local function zoomTo(target)
	P.mouse(PARK_X, PARK_Y) P.wait(10)
	local steps = 0
	while math.abs(core:getZoom(0) - target) > 0.01 and steps < 14 do
		P.wheel(core:getZoom(0) > target and 1 or -1)
		P.wait(40)
		steps = steps + 1
	end
	P.wait(60)
	P.emit("round", { zoom_target = target, zoom = core:getZoom(0), steps = steps })
end

-- zoom 1: the character behind the container (A), then in front (B)
round("A_z100")
stand(best.b)
P.wait(240)
loot:refreshBackpacks() P.wait(60)
round("B_z100")
stand(best.a)
P.wait(240)
loot:refreshBackpacks() P.wait(60)

standNear(best.a)
P.wait(240)
loot:refreshBackpacks() P.wait(60)
round("A2_z100")
standNear(best.b)
P.wait(240)
loot:refreshBackpacks() P.wait(60)
round("B2_z100")
stand(best.a)
P.wait(240)
loot:refreshBackpacks() P.wait(60)

-- fog: the climate manager's admin override (public Lua)
local okFog = pcall(function()
	local cm = getClimateManager()
	local fog = cm:getClimateFloat(ClimateManager.FLOAT_FOG_INTENSITY)
	fog:setEnableAdmin(true)
	fog:setAdminValue(1.0)
end)
P.emit("round", { fog_set = tostring(okFog) })
P.wait(300)
do
	if buttonOf(T) and floorButton() then
		choose(false)
		twice("A_fog", "none")
		choose(true)
		twice("A_fog", "sel")
		choose(false)
	end
end
pcall(function() getClimateManager():getClimateFloat(ClimateManager.FLOAT_FOG_INTENSITY):setEnableAdmin(false) end)
P.wait(300)

-- zoom 0.5, 0.25, then 2 (the character behind)
for _, z in ipairs({ 0.5, 0.25, 0.75, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5 }) do
	zoomTo(z)
	P.wait(60)
	round(string.format("A_z%03d", math.floor(z * 100 + 0.5)))
end
zoomTo(1.0)

-- door and window: the flags set by hand, as the shipped Lua does for the build window (all of them are public setters), at zoom 1
local function nearestOf(test)
	local bestO, bestD
	for dx = -16, 16 do
		for dy = -16, 16 do
			local sq = getCell():getGridSquare(TX + dx, TY + dy, 0)
			if sq then
				local objects = sq:getObjects()
				for i = 0, objects:size() - 1 do
					local o = objects:get(i)
					if test(o) then
						local d = math.abs(dx) + math.abs(dy)
						if not bestD or d < bestD then bestO, bestD = o, d end
					end
				end
			end
		end
	end
	return bestO
end
for _, kind in ipairs({ "door", "window" }) do
	local o = nearestOf(function(x) return instanceof(x, kind == "door" and "IsoDoor" or "IsoWindow") end)
	if o then
		local sq = o:getSquare()
		local standSq = getCell():getGridSquare(sq:getX() + 1, sq:getY() + 1, 0)
		if standSq then stand(standSq) end
		P.wait(240)
		for _ = 1, 3 do
			local g = floorButton()
			if g then press(g) park() P.wait(10) end
			if loot.inventory and tostring(loot.inventory:getType()) == "floor" then break end
		end
		P.emit("round", { floor_selected = tostring(loot.inventory and tostring(loot.inventory:getType())) })
		P.emit("round", { kind = kind, square = sq:getX() .. "," .. sq:getY(), sprite = tostring(o:getSpriteName()), north = tostring(o:getNorth()) })
		park()
		P.wait(20)
		P.shot("hp_" .. kind .. "_off_a")
		local oc = core:getObjectHighlitedColor()
		o:setOutlineHighlight(0, true)
		o:setOutlineHlAttached(0, true)
		o:setOutlineHighlightCol(0, oc:getR(), oc:getG(), oc:getB(), 1.0)
		P.wait(20)
		P.shot("hp_" .. kind .. "_outline_a")
		P.wait(6)
		P.shot("hp_" .. kind .. "_outline_b")
		o:setOutlineHighlight(0, false)
		o:setOutlineHlAttached(0, false)
	else
		P.emit("round", { kind = kind, error = "none within 16" })
	end
end
P.emit("done", {})
