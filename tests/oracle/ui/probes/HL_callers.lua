-- context: world
-- Object highlight callers, the stock probes H2, H4(b), H6 and H8 of spec/QUESTIONS.md "OBJ-HIGHLIGHT callers" (task: run the stock probes that were not run; harness author, 2026-11-17).
-- Rows (P.emit tags): `h2` (the one-argument outline setters over frames, per player), `h4_corpse` (the world menu on a corpse, the pointer moved down the menu, the corpse's flags at each
-- stop), `h6` (remembered and never-seen squares: where the character stood, the square's seen and could-see answers, the flags), `h8` (a window with a curtain: the window, the
-- curtain, a window without), `done`. Shots `hc_<case>_<state>` (state off | on), taken with the pointer parked and the world settled; analysed by tools/parity/object_highlight_outline/callers.py.
-- Public Lua API only. Run:
--   python3 tools/oracle/resource_guard.py run --role ui -- python3 tools/oracle/ui_oracle.py --accept-tos --label hl_callers --script tests/oracle/ui/probes/HL_callers.lua
local core = getCore()
local player = getSpecificPlayer(0)
local function S(v) if v == nil then return "nil" end return tostring(v) end
local ui = UIManager.getUI()
for i = 0, ui:size() - 1 do
	local t = ui:get(i):getTable()
	if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
end
getGameTime():setTimeOfDay(12.0)
P.wait(60)

local function doorNear(cx, cy, most)
	for r = 0, most do
		for dx = -r, r do for dy = -r, r do
			if math.max(math.abs(dx), math.abs(dy)) == r then
				local sq = getCell():getGridSquare(cx + dx, cy + dy, 0)
				if sq then
					local objects = sq:getObjects()
					for i = 0, objects:size() - 1 do if instanceof(objects:get(i), "IsoDoor") then return objects:get(i) end end
				end
			end
		end end
	end
end
local function standAt(x, y) player:setX(x) player:setY(y) P.call(player, "setLx", x) P.call(player, "setLy", y) end
local function park() P.mouse(1200, 100) P.wait(15) end

local door = doorNear(math.floor(player:getX()), math.floor(player:getY()), 40)
if not door then P.emit("done", { error = "no door near the start" }) return end
local DX, DY = door:getSquare():getX(), door:getSquare():getY()
local sx, sy = DX + 0.5, DY + 0.5
if door:getNorth() then sy = sy - 1 else sx = sx - 1 end
standAt(sx, sy)
P.wait(240)
P.emit("scene", { door = DX .. "," .. DY, north = S(door:getNorth()), stand = sx .. "," .. sy, start = S(player:getX()) .. "," .. S(player:getY()) })

-- ---------------------------------------------------------------- H2: the one-argument outline setters, per player, over frames
local function read(o, name, i)
	local ok, v
	if i == nil then ok, v = pcall(function() return o[name](o) end) else ok, v = pcall(function() return o[name](o, i) end) end
	return ok and S(v) or "err"
end
local function four(o, name) return read(o, name, 0) .. "/" .. read(o, name, 1) .. "/" .. read(o, name, 2) .. "/" .. read(o, name, 3) end
local function h2case(case, act)
	pcall(function() door:setOutlineHighlight(false) door:setOutlineHlAttached(false) end)
	pcall(function() for i = 0, 3 do door:setOutlineHighlight(i, false) door:setOutlineHlAttached(i, false) end end)
	pcall(function() door:setHighlighted(false, false) end)
	P.wait(3)
	local before = { on = four(door, "isOutlineHighlight"), att = four(door, "isOutlineHlAttached"), any = read(door, "isOutlineHighlight") }
	local ok, e = pcall(act)
	local series = {}
	for f = 0, 5 do
		series[#series + 1] = four(door, "isOutlineHighlight") .. "|" .. four(door, "isOutlineHlAttached") .. "|" .. read(door, "isOutlineHighlight") .. "|" .. read(door, "isHighlighted")
		P.wait(1)
	end
	P.emit("h2", { case = case, ok = ok, err = ok and "" or S(e), before_on = before.on, before_att = before.att, before_any = before.any, series = table.concat(series, " ; ") })
end
h2case("outline_true", function() door:setOutlineHighlight(true) end)
h2case("outline_false_after_true", function() door:setOutlineHighlight(true) door:setOutlineHighlight(false) end)
h2case("outline_p1_true", function() door:setOutlineHighlight(1, true) end)
h2case("outline_p2_true_then_all_false", function() door:setOutlineHighlight(2, true) door:setOutlineHighlight(false) end)
h2case("outline_p0_true_p0_false", function() door:setOutlineHighlight(0, true) door:setOutlineHighlight(0, false) end)
h2case("attached_true", function() door:setOutlineHlAttached(true) end)
h2case("attached_p3_true", function() door:setOutlineHlAttached(3, true) end)
h2case("blink_true", function() door:setOutlineHlBlink(true) end)
h2case("blink_p1_true", function() door:setOutlineHlBlink(1, true) end)
h2case("highlighted_one_arg_with_outline", function() door:setOutlineHighlight(true) door:setHighlighted(true) end)
h2case("highlighted_true_false_with_outline_one_arg", function() door:setHighlighted(true, false) door:setOutlineHighlight(true) end)
pcall(function() door:setOutlineHighlight(false) door:setOutlineHlAttached(false) door:setHighlighted(false, false) end)

-- ---------------------------------------------------------------- H4(b): a corpse and the world menu's grab-corpse entry
local function corpseSquare()
	for _, d in ipairs({ { 2, 0 }, { 0, 2 }, { -2, 0 }, { 0, -2 }, { 2, 2 }, { 3, 0 } }) do
		local sq = getCell():getGridSquare(math.floor(player:getX()) + d[1], math.floor(player:getY()) + d[2], 0)
		if sq and sq:isFree(false) then return sq end
	end
end
local function flagsOf(o)
	if not o then return "none" end
	return table.concat({ read(o, "isHighlighted"), read(o, "isHighlighted", 0), read(o, "isOutlineHighlight", 0), read(o, "isOutlineHlAttached", 0), read(o, "getHighlightColor", 0) }, "/")
end
local function corpseProbe()
	local sq = corpseSquare()
	if not sq then P.emit("h4_corpse", { err = "no free square" }) return end
	-- a corpse made by the game's own death path (a body added by hand left a body with no square and the picker raised a null pointer every frame)
	local zz = nil
	local list = addZombiesInOutfit(sq:getX() + 0.5, sq:getY() + 0.5, 0, 1, "Generic01", 0, false, false, false, false, false, false, 1.0)
	zz = list and list:size() > 0 and list:get(0) or nil
	local body, how = nil, "kill"
	if zz then
		P.wait(10)
		local ok, e = pcall(function() zz:setHealth(0) zz:Kill(player) end)
		how = ok and "Kill" or ("Kill:" .. S(e):sub(1, 60))
		P.wait(120)
	end
	P.wait(30)
	local found = sq:getDeadBody()
	local sq2 = sq
	P.emit("h4_corpse", { step = "made", how = how, square = sq:getX() .. "," .. sq:getY(), zsquare = sq2 and (sq2:getX() .. "," .. sq2:getY()) or "none", onSquare = S(found), flags = flagsOf(found) })
	body = found
	if sq2 then sq = sq2 end
	if not body then return end
	local sxp, syp = ISCoordConversion.ToScreen(sq:getX() + 0.5, sq:getY() + 0.5, 0)
	P.mouse(math.floor(sxp) - 8, math.floor(syp) - 6) P.wait(8)
	P.mouse(math.floor(sxp), math.floor(syp)) P.wait(20)
	P.click(3) P.wait(25)
	local ctx = getPlayerContextMenu and getPlayerContextMenu(0) or ISContextMenu.instance
	if not ctx or not ctx.options then P.emit("h4_corpse", { step = "menu", err = "no menu after the right click" }) return end
	local names, fields = {}, {}
	for i, o in ipairs(ctx.options) do
		names[#names + 1] = S(o.name)
		if i <= 3 then for k, v in pairs(o) do if type(v) == "function" or type(v) == "boolean" or type(v) == "string" then fields[#fields + 1] = i .. "." .. S(k) end end end
	end
	P.emit("h4_corpse", { step = "menu", x = S(ctx:getX()), y = S(ctx:getY()), w = S(ctx:getWidth()), h = S(ctx:getHeight()), options = table.concat(names, "|"), fields = table.concat(fields, ",") })
	-- the pointer down the menu in steps of 4 pixels: which entry is under it and the corpse's flags
	local mx, my, mw, mh = ctx:getX(), ctx:getY(), ctx:getWidth(), ctx:getHeight()
	local last = nil
	for y = my + 2, my + mh - 2, 4 do
		P.mouse(math.floor(mx + 24), math.floor(y)) P.wait(4)
		local over = S(ctx.mouseOver)
		local fl = flagsOf(body)
		if over .. fl ~= last then
			last = over .. fl
			local nm = ctx.options[tonumber(ctx.mouseOver) or 0] and S(ctx.options[tonumber(ctx.mouseOver)].name) or "none"
			P.emit("h4_corpse", { step = "scan", y = y - my, over = over, entry = nm, flags = fl })
		end
	end
	P.mouse(1200, 100) P.wait(10)
	P.emit("h4_corpse", { step = "pointer_away", flags = flagsOf(body) })
	pcall(function() ctx:closeAll() end)
	P.wait(10)
	P.emit("h4_corpse", { step = "menu_closed", flags = flagsOf(body) })
	pcall(function() body:removeFromWorld() body:removeFromSquare() end)
end

-- ---------------------------------------------------------------- the picture helper
local function shotPair(case, o, setOn, setOff)
	park()
	pcall(setOff)
	P.wait(40)
	P.shot("hc_" .. case .. "_off")
	P.wait(4)
	local ok, e = pcall(setOn)
	P.wait(40)
	P.shot("hc_" .. case .. "_on")
	P.wait(4)
	pcall(setOff)
	local sxp, syp = 0, 0
	if o then sxp, syp = ISCoordConversion.ToScreen(o:getSquare():getX() + 0.5, o:getSquare():getY() + 0.5, 0) end
	return ok, e, sxp, syp
end
local function litAll(o) return function() o:setHighlightColor(0.9, 1.0, 0.0, 1.0) o:setHighlighted(true, false) end end
local function unlit(o) return function() pcall(function() o:setHighlighted(false, false) end) end end

-- ---------------------------------------------------------------- H8: a window with a curtain, the curtain alone, a window without
local function windowSearch(cx, cy, radius, wantCurtain)
	local best
	for dx = -radius, radius do for dy = -radius, radius do
		local sq = getCell():getGridSquare(cx + dx, cy + dy, 0)
		if sq then
			local objects = sq:getObjects()
			for i = 0, objects:size() - 1 do
				local o = objects:get(i)
				if instanceof(o, "IsoWindow") then
					local has = false
					pcall(function() has = o:HasCurtains() ~= nil end)
					if has == wantCurtain then
						local score = math.abs(dx) + math.abs(dy)
						if not best or score < best.score then best = { score = score, o = o } end
					end
				end
			end
		end
	end end
	return best and best.o
end
local function h8()
	local cx, cy = math.floor(player:getX()), math.floor(player:getY())
	local withC, without = windowSearch(cx, cy, 24, true), windowSearch(cx, cy, 24, false)
	local function describe(w) if not w then return "none" end return w:getSquare():getX() .. "," .. w:getSquare():getY() .. (w:getNorth() and "N" or "W") end
	P.emit("h8", { step = "scene", with_curtain = describe(withC), without = describe(without) })
	for _, t in ipairs({ { "with", withC }, { "without", without } }) do
		local w = t[2]
		if w then
			local sq = w:getSquare()
			standAt(sq:getX() + (w:getNorth() and 0.5 or -0.5), sq:getY() + (w:getNorth() and -0.5 or 0.5))
			P.wait(200)
			local curtain = nil
			pcall(function() curtain = w:HasCurtains() end)
			local ok, e, px, py = shotPair("h8_" .. t[1] .. "_window", w, litAll(w), unlit(w))
			P.emit("h8", { step = "window", which = t[1], ok = ok, err = ok and "" or S(e), x = px, y = py, curtain = S(curtain), flags = flagsOf(w), north = S(w:getNorth()), open = S(w:IsOpen()) })
			if curtain then
				local ok2, e2, px2, py2 = shotPair("h8_" .. t[1] .. "_curtain", curtain, litAll(curtain), unlit(curtain))
				P.emit("h8", { step = "curtain", which = t[1], ok = ok2, err = ok2 and "" or S(e2), x = px2, y = py2, flags = flagsOf(curtain), closed = S(curtain.IsOpen and curtain:IsOpen()) })
			end
		end
	end
end
h8()

-- ---------------------------------------------------------------- H6: a remembered square and a never-seen one
local function containerSearch(cx, cy, radius, wantSeen, avoid)
	local best
	for dx = -radius, radius do for dy = -radius, radius do
		local sq = getCell():getGridSquare(cx + dx, cy + dy, 0)
		if sq and (not avoid or sq ~= avoid) then
			local seen = false
			pcall(function() seen = sq:isSeen(0) end)
			local room = nil
			pcall(function() room = sq:getRoom() end)
			if room and (seen and true or false) == wantSeen then
				local objects = sq:getObjects()
				for i = 0, objects:size() - 1 do
					local o = objects:get(i)
					if o:getContainerCount() > 0 and not instanceof(o, "IsoWorldInventoryObject") and not instanceof(o, "BaseVehicle") then
						local score = math.abs(dx) + math.abs(dy)
						if not best or score < best.score then best = { score = score, o = o, sq = sq } end
					end
				end
			end
		end
	end end
	return best
end
local function onScreen(sq)
	local x, y = ISCoordConversion.ToScreen(sq:getX() + 0.5, sq:getY() + 0.5, 0)
	return x > 80 and x < 1200 and y > 80 and y < 640
end
local function outsideSpots(sq, from, to)
	local out = {}
	for dx = -to, to do for dy = -to, to do
		local d = math.max(math.abs(dx), math.abs(dy))
		if d >= from then
			local s = getCell():getGridSquare(sq:getX() + dx, sq:getY() + dy, 0)
			local room = nil
			pcall(function() room = s and s:getRoom() end)
			if s and s:isFree(false) and not room then out[#out + 1] = s end
		end
	end end
	return out
end
local function ask(sq, name) local ok, v = pcall(function() return sq[name](sq, 0) end) return ok and S(v) or "err" end
local function h6()
	local cx, cy = math.floor(player:getX()), math.floor(player:getY())
	local seenOne = containerSearch(cx, cy, 14, false)       -- any room container; its square is then visited
	if not seenOne then P.emit("h6", { step = "error", err = "no room container near" }) return end
	local T, tsq = seenOne.o, seenOne.sq
	-- visit: stand on a free square beside it inside the room
	local inside
	for _, d in ipairs({ { 0, -1 }, { -1, 0 }, { 0, 1 }, { 1, 0 } }) do
		local s = getCell():getGridSquare(tsq:getX() + d[1], tsq:getY() + d[2], 0)
		local room = nil
		pcall(function() room = s and s:getRoom() end)
		if s and s:isFree(false) and room then inside = s break end
	end
	if not inside then P.emit("h6", { step = "error", err = "no free square beside the container" }) return end
	standAt(inside:getX() + 0.5, inside:getY() + 0.5)
	P.wait(240)
	P.emit("h6", { step = "visited", container = tsq:getX() .. "," .. tsq:getY(), ctype = S(T:getContainer() and T:getContainer():getType()), seen = ask(tsq, "isSeen"), canSee = ask(tsq, "isCanSee"), couldSee = ask(tsq, "isCouldSee") })
	-- a spot outside the building, 3 to 8 squares away, from which the square is not in sight
	local chosen
	for _, s in ipairs(outsideSpots(tsq, 2, 6)) do
		standAt(s:getX() + 0.5, s:getY() + 0.5)
		P.wait(30)
		local cs, cl = ask(tsq, "isCanSee"), ask(tsq, "isCouldSee")
		if cs == "false" and cl == "false" and onScreen(tsq) then chosen = s break end
	end
	if not chosen then P.emit("h6", { step = "error", err = "no outside spot without sight of the square" }) return end
	P.wait(150)
	P.emit("h6", { step = "remembered_spot", stand = chosen:getX() .. "," .. chosen:getY(), container = tsq:getX() .. "," .. tsq:getY(), seen = ask(tsq, "isSeen"), canSee = ask(tsq, "isCanSee"), couldSee = ask(tsq, "isCouldSee") })
	local ok, e, px, py = shotPair("h6_remembered", T, litAll(T), unlit(T))
	P.emit("h6", { step = "remembered_shots", ok = ok, err = ok and "" or S(e), x = px, y = py, flags = flagsOf(T), seen = ask(tsq, "isSeen"), canSee = ask(tsq, "isCanSee") })
	-- a never-seen container nearby (another room), from the same spot or a nearby one
	local other = nil
	for r = 3, 12 do
		local cand = containerSearch(chosen:getX(), chosen:getY(), r, false, tsq)
		if cand and onScreen(cand.sq) then other = cand break end
	end
	if other then
		local o2, osq = other.o, other.sq
		P.emit("h6", { step = "unseen_candidate", container = osq:getX() .. "," .. osq:getY(), seen = ask(osq, "isSeen"), canSee = ask(osq, "isCanSee"), couldSee = ask(osq, "isCouldSee") })
		local ok2, e2, px2, py2 = shotPair("h6_unseen", o2, litAll(o2), unlit(o2))
		P.emit("h6", { step = "unseen_shots", ok = ok2, err = ok2 and "" or S(e2), x = px2, y = py2, flags = flagsOf(o2), seen = ask(osq, "isSeen"), canSee = ask(osq, "isCanSee") })
	else
		P.emit("h6", { step = "unseen_candidate", err = "none" })
	end
end
h6()
corpseProbe()
P.emit("done", {})
