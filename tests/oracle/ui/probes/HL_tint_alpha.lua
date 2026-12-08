-- context: world
-- Tint alpha of a highlighted container (task OBJ-HIGHLIGHT-5, harness author, 2026-11-21): is the tint drawn over the object as an opaque replacement, or blended, and does the blend follow the
-- object's own fade (the cut-away)? The camera stays put (the character stands away from the container), so every state of one target is the same picture but for the object:
--   f000  the object's alpha held at 0: the background alone (what lies behind the object)
--   f100 f075 f050 f025  the object's alpha (and target alpha) held at that value each tick, `none` = not highlighted, `sel` = highlighted with the loot window's colour (set by the
--         public setters: highlighted true, held; colour = the client option objHighlitedColor; outline off)
--   nat_a nat_b  the character stands beside the container, behind it (x+y smaller) and in front of it: the cut-away's own fade; none and sel, alpha read back
-- Every state is pictured three times (`a`, `b`, `c`: the stock's own noise). Rows `target`, `state` (alpha and target alpha read back at the picture), `done`. Public Lua API only.
-- Shots `ta<N>_<state>_<none|sel>_<a|b|c>`, N the target number in the `target` rows.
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
local MAX_TARGETS = 10
local SCAN_RADIUS = 14
local TYPE_WANTED = { counter = 3, fridge = 2, shelves = 2, dresser = 2, wardrobe = 1, crate = 1, sidetable = 1, bin = 1, other = 1 }
local function roomOf(sq) local ok, v = pcall(function() return sq:getRoom() end) return ok and v or nil end
local function isFree(sq) local ok, v = pcall(function() return sq:isFree(false) end) return ok and v end
local function screenOf(x, y) local sx, sy = ISCoordConversion.ToScreen(x, y, 0) return sx, sy end

local function collect()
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
								if perType[key] <= TYPE_WANTED[key] then
									found[#found + 1] = { o = o, sq = sq, ctype = ctype, index = i }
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

local targets = collect()
P.emit("target", { start = string.format("%.1f,%.1f", player:getX(), player:getY()), n = #targets, objcol = tostring(core:getObjectHighlitedColor()) })

-- hold an object's alpha: set each tick and each render so the fade step cannot move it between two pictures
local holdObject, holdAlpha = nil, nil
local function hold()
	if holdObject then
		holdObject:setAlpha(0, holdAlpha)
		holdObject:setTargetAlpha(0, holdAlpha)
	end
end
Events.OnTick.Add(hold)
Events.OnRenderTick.Add(hold)

local function standAt(x, y)
	player:setX(x) player:setY(y) P.call(player, "setLx", x) P.call(player, "setLy", y)
end
local function stand(sq) standAt(sq:getX() + 0.5, sq:getY() + 0.5) end
local function standAndSettle(sq)
	stand(sq)
	getGameTime():setTimeOfDay(12.0)
	P.wait(240)
end

local colour = core:getObjectHighlitedColor()
local function tintOn(o) o:setHighlighted(0, true, false) o:setHighlightColor(0, colour) o:setOutlineHighlight(0, false) end
local function tintOff(o) o:setHighlighted(0, false, false) end

local function standSquares(t)
	local x, y = t.sq:getX(), t.sq:getY()
	local room = roomOf(t.sq)
	local tx, ty = screenOf(x + 0.5, y + 0.5)
	local best
	for dx = -5, 5 do
		for dy = -5, 5 do
			local d = math.max(math.abs(dx), math.abs(dy))
			local sq = getCell():getGridSquare(x + dx, y + dy, 0)
			if d >= 2 and sq and isFree(sq) and roomOf(sq) == room then
				local sx, sy = screenOf(sq:getX() + 0.5, sq:getY() + 0.5)
				local ox, oy = sx - tx, sy - ty
				if math.abs(ox) >= 130 and math.abs(ox) <= 420 and math.abs(oy) <= 160 then
					local score = math.abs(math.abs(ox) - 180) + math.abs(oy) * 0.3
					if not best or score < best.score then best = { score = score, sq = sq } end
				end
			end
		end
	end
	return best and best.sq
end
local function besideSquares(t)
	local x, y = t.sq:getX(), t.sq:getY()
	local room = roomOf(t.sq)
	local function pick(list)
		for _, p in ipairs(list) do
			local s = getCell():getGridSquare(p[1], p[2], 0)
			if s and isFree(s) and roomOf(s) == room then return s end
		end
	end
	return pick({ { x, y - 1 }, { x - 1, y } }), pick({ { x, y + 1 }, { x + 1, y } })
end

local function readState(n, state, kind)
	local t = targets[n]
	local ok, a = pcall(function() return t.o:getAlpha(0) end)
	local ok2, ta = pcall(function() return t.o:getTargetAlpha(0) end)
	P.emit("state", { n = n, state = state, kind = kind, alpha = ok and a or "err", target_alpha = ok2 and ta or "err", highlighted = tostring(t.o:isHighlighted(0)),
		zoom = core:getZoom(0), player = string.format("%.2f,%.2f", player:getX(), player:getY()) })
end
local function threePictures(n, state, kind)
	readState(n, state, kind)
	for _, rep in ipairs({ "a", "b", "c" }) do
		P.shot(string.format("ta%d_%s_%s_%s", n, state, kind, rep))
		P.wait(6)
	end
	readState(n, state, kind)
end
local function both(n, state)
	local t = targets[n]
	tintOff(t.o)
	P.wait(12)
	threePictures(n, state, "none")
	tintOn(t.o)
	P.wait(12)
	threePictures(n, state, "sel")
	tintOff(t.o)
	P.wait(6)
end

P.mouse(1200, 690)
for n, t in ipairs(targets) do
	local sx, sy = screenOf(t.sq:getX() + 0.5, t.sq:getY() + 0.5)
	local far = standSquares(t)
	local a, b = besideSquares(t)
	P.emit("target", { n = n, ctype = t.ctype, sprite = tostring(t.o:getSpriteName()), square = t.sq:getX() .. "," .. t.sq:getY(), index = t.index,
		stand = far and (far:getX() .. "," .. far:getY()) or "none", a = a and (a:getX() .. "," .. a:getY()) or "none", b = b and (b:getX() .. "," .. b:getY()) or "none",
		screen_before = string.format("%.0f,%.0f", sx, sy), room = tostring(roomOf(t.sq) ~= nil) })
	if far then
		standAndSettle(far)
		local cx, cy = screenOf(t.sq:getX() + 0.5, t.sq:getY() + 0.5)
		P.emit("target", { n = n, screen = string.format("%.0f,%.0f", cx, cy), phase = "far" })
		for _, f in ipairs({ 0, 100, 75, 50, 25 }) do
			holdObject, holdAlpha = t.o, f / 100
			P.wait(30)
			both(n, string.format("f%03d", f))
		end
		holdObject = nil
		P.wait(60)
	end
	if a then
		standAndSettle(a)
		P.wait(120)
		both(n, "nat_a")
	end
	if b then
		standAndSettle(b)
		P.wait(120)
		both(n, "nat_b")
	end
end
Events.OnTick.Remove(hold)
Events.OnRenderTick.Remove(hold)
P.emit("done", {})
