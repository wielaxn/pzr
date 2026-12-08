-- context: world
-- Tint alpha, second pass (task OBJ-HIGHLIGHT-5, harness author, 2026-11-21): the same containers as HL_tint_alpha.lua (squares and places in the square's list from its `target` rows, fixed below),
-- now with the character on a square BESIDE the container (behind it, x+y smaller: `a`; in front of it: `b`), where the cut-away fades the container by itself, and with the loot window open
-- (moved to the top left so it does not cover the container). At each such stand, the camera does not move between states:
--   <w>_f000 the container's alpha held at 0 (background alone), <w>_f100 held at 1 (plain S, tinted T), <w>_f050 held at 0.5,
--   <w>_nat  the container's own fade (alpha read back), none and sel (sel: the setters, held each tick against the page's own clearing of the flag),
--   <w>_pane_none, <w>_pane_sel   the REAL selection: the loot window's button for the container pressed with the real pointer (outline option off: tint only) and the floor's button pressed
-- Every state pictured three times (`a`, `b`, `c`). Shots `tn<N>_<w>_<state>_<none|sel>_<a|b|c>` (pane states `tn<N>_<w>_pane_<none|sel>_<rep>`). Rows `target`, `state`, `done`. Public Lua API only.
local core = getCore()
local player = getSpecificPlayer(0)
local ui = UIManager.getUI()
for i = 0, ui:size() - 1 do
	local t = ui:get(i):getTable()
	if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
end
P.wait(60)
pcall(function()
	local fog = getClimateManager():getClimateFloat(ClimateManager.FLOAT_FOG_INTENSITY)
	fog:setEnableAdmin(true)
	fog:setAdminValue(0.0)
end)
-- the containers near the start (the stock's start place is random per run): a few of each kind, nearest first
local MAX_TARGETS = 8
local SCAN_RADIUS = 14
local TYPE_WANTED = { counter = 2, fridge = 1, shelves = 1, dresser = 1, wardrobe = 1, stove = 1, crate = 1, sidetable = 1, bin = 1, other = 1 }
local function collectTargets()
	local px, py = math.floor(player:getX()), math.floor(player:getY())
	local found, perType = {}, {}
	for r = 0, SCAN_RADIUS do
		for dx = -r, r do
			for dy = -r, r do
				if math.max(math.abs(dx), math.abs(dy)) == r then
					local sq = getCell():getGridSquare(px + dx, py + dy, 0)
					if sq and #found < MAX_TARGETS then
						local objects = sq:getObjects()
						for i = 0, objects:size() - 1 do
							local o = objects:get(i)
							if o:getContainerCount() > 0 and not instanceof(o, "IsoWorldInventoryObject") and not instanceof(o, "BaseVehicle") then
								local ctype = tostring(o:getContainer():getType())
								local key = TYPE_WANTED[ctype] and ctype or "other"
								perType[key] = (perType[key] or 0) + 1
								if perType[key] <= TYPE_WANTED[key] and #found < MAX_TARGETS then
									found[#found + 1] = { n = #found + 1, x = sq:getX(), y = sq:getY(), index = i, ctype = ctype }
								end
							end
						end
					end
				end
			end
		end
	end
	return found
end
local TARGETS = collectTargets()
P.emit("target", { start = string.format("%.1f,%.1f", player:getX(), player:getY()), n = #TARGETS })
local LOOT_X, LOOT_Y = 70, 0
local SETTLE_FRAMES = 240
local FADE_FRAMES = 90

local function roomOf(sq) local ok, v = pcall(function() return sq:getRoom() end) return ok and v or nil end
local function isFree(sq) local ok, v = pcall(function() return sq:isFree(false) end) return ok and v end

local colour = core:getObjectHighlitedColor()
local holdObject, holdAlpha, holdTint = nil, nil, false
local function hold()
	if holdObject then
		if holdAlpha then
			holdObject:setAlpha(0, holdAlpha)
			holdObject:setTargetAlpha(0, holdAlpha)
		end
		if holdTint then
			holdObject:setHighlighted(0, true, false)
			holdObject:setHighlightColor(0, colour)
			holdObject:setOutlineHighlight(0, false)
		end
	end
end
Events.OnTick.Add(hold)
Events.OnRenderTick.Add(hold)

local function standAt(x, y)
	player:setX(x) player:setY(y) P.call(player, "setLx", x) P.call(player, "setLy", y)
end
local function stand(sq)
	standAt(sq:getX() + 0.5, sq:getY() + 0.5)
	getGameTime():setTimeOfDay(12.0)
	P.wait(SETTLE_FRAMES)
end
local function objectOf(t)
	local sq = getCell():getGridSquare(t.x, t.y, 0)
	if not sq then return nil, nil end
	local objects = sq:getObjects()
	if t.index >= objects:size() then return nil, sq end
	local o = objects:get(t.index)
	if o:getContainerCount() == 0 then return nil, sq end
	return o, sq
end
-- free squares beside the container (the eight neighbours), in its room: the one with the smallest x+y (behind) and the one with the largest (in front)
local function besideSquares(sq)
	local room = roomOf(sq)
	local behind, front
	for dx = -1, 1 do
		for dy = -1, 1 do
			if dx ~= 0 or dy ~= 0 then
				local s = getCell():getGridSquare(sq:getX() + dx, sq:getY() + dy, 0)
				if s and isFree(s) and roomOf(s) == room then
					if not behind or dx + dy < behind.k then behind = { k = dx + dy, sq = s } end
					if not front or dx + dy > front.k then front = { k = dx + dy, sq = s } end
				end
			end
		end
	end
	return behind and behind.k < 0 and behind.sq or nil, front and front.k > 0 and front.sq or nil
end

local loot = getPlayerLoot(0)
local function buttonOf(o)
	for _, b in ipairs(loot.backpacks or {}) do
		local inv = b.inventory
		if inv and inv:getParent() == o then return b end
	end
end
local function floorButton()
	for _, b in ipairs(loot.backpacks or {}) do
		if b.inventory and tostring(b.inventory:getType()) == "floor" then return b end
	end
end
local PARK_X, PARK_Y = 1200, 690
local function park() P.mouse(PARK_X, PARK_Y) P.wait(15) end
local function press(b)
	P.mouse(b:getAbsoluteX() + b:getWidth() / 2, b:getAbsoluteY() + b:getHeight() / 2) P.wait(10)
	P.click(1) P.wait(10)
end
local function choose(o, wantBox)
	for _ = 1, 3 do
		local b = wantBox and buttonOf(o) or floorButton()
		if b then press(b) end
		park()
		P.wait(10)
		if ((loot.inventory and loot.inventory:getParent() == o) and true or false) == wantBox then return true end
	end
	return false
end

local function readState(tag, state, kind, o)
	local ok, a = pcall(function() return o:getAlpha(0) end)
	local ok2, ta = pcall(function() return o:getTargetAlpha(0) end)
	P.emit("state", { tag = tag, state = state, kind = kind, alpha = ok and a or "err", target_alpha = ok2 and ta or "err", highlighted = tostring(o:isHighlighted(0)),
		zoom = core:getZoom(0), player = string.format("%.2f,%.2f", player:getX(), player:getY()) })
end
local function pictures(tag, state, kind, o)
	readState(tag, state, kind, o)
	for _, rep in ipairs({ "a", "b", "c" }) do
		P.shot(string.format("%s_%s_%s_%s", tag, state, kind, rep))
		P.wait(6)
	end
	readState(tag, state, kind, o)
end
local function pair(tag, state, o)
	holdTint = false
	o:setHighlighted(0, false, false)
	P.wait(12)
	pictures(tag, state, "none", o)
	holdTint = true
	P.wait(12)
	pictures(tag, state, "sel", o)
	holdTint = false
	o:setHighlighted(0, false, false)
	P.wait(6)
end

local function atStand(t, o, w, sq)
	local tag = string.format("tn%d_%s", t.n, w)
	stand(sq)
	loot:setVisible(true) loot:setPinned() loot:setX(LOOT_X) loot:setY(LOOT_Y) loot:refreshBackpacks()
	P.wait(60)
	P.emit("target", { n = t.n, where = w, stand = sq:getX() .. "," .. sq:getY() })
	holdObject = o
	-- the container's own fade first
	holdAlpha = nil
	pair(tag, "nat", o)
	-- then the held alphas
	for _, f in ipairs({ 0, 100, 50 }) do
		holdAlpha = f / 100
		P.wait(30)
		pair(tag, string.format("f%03d", f), o)
	end
	holdAlpha, holdObject = nil, nil
	P.wait(FADE_FRAMES)
	-- the real selection through the loot window
	core:setOptionDoContainerOutline(false)
	loot:refreshBackpacks()
	P.wait(30)
	if buttonOf(o) and floorButton() then
		choose(o, false)
		P.wait(20)
		pictures(tag, "pane", "none", o)
		local ok = choose(o, true)
		P.wait(20)
		P.emit("state", { tag = tag, state = "pane", kind = "chosen", ok = tostring(ok), colour = tostring(o:getHighlightColor(0)), highlighted = tostring(o:isHighlighted(0)) })
		pictures(tag, "pane", "sel", o)
		choose(o, false)
	else
		P.emit("state", { tag = tag, state = "pane", kind = "no_button" })
	end
	core:setOptionDoContainerOutline(true)
	P.wait(30)
end

P.mouse(PARK_X, PARK_Y)
for _, t in ipairs(TARGETS) do
	local o, sq = objectOf(t)
	if not o then
		-- the square is not loaded until the character is near: go near, then look again
		local near = getCell():getGridSquare(t.x, t.y + 2, 0)
		standAt(t.x + 0.5, t.y + 2.5)
		P.wait(240)
		o, sq = objectOf(t)
	end
	if o then
		P.emit("target", { n = t.n, ctype = t.ctype, sprite = tostring(o:getSpriteName()), square = t.x .. "," .. t.y, index = t.index })
		local a, b = besideSquares(sq)
		if a then atStand(t, o, "a", a) end
		if b then atStand(t, o, "b", b) end
		if not a and not b then P.emit("target", { n = t.n, error = "no square beside" }) end
	else
		P.emit("target", { n = t.n, error = "container not found" })
	end
end
Events.OnTick.Remove(hold)
Events.OnRenderTick.Remove(hold)
P.emit("done", {})
