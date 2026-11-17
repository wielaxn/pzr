-- Probe (TRASH-TAKE): `DistToProper` of a square to a map object (the walk-to-container helper asks it) and of a character to an object, with the objects'
-- own coordinates. Server script (tools/oracle/sim.py --script ... --bot).
local ctx = ...
local function E(tag, t) t = t or {} t.tag = tag ctx.emit(t) end
local bot = ctx.player()
local ok, err = pcall(function()
	local bx, by = math.floor(bot:getX()), math.floor(bot:getY())
	E("bot", {x = bot:getX(), y = bot:getY()})
	local cell = getCell()
	local function try(label, f) local good, v = pcall(f) return label .. "=" .. tostring(good and v or ("ERR " .. tostring(v):sub(1, 40))) end
	local rows = 0
	for dx = -6, 6, 2 do for dy = -6, 6, 3 do
		local sq = cell:getGridSquare(bx + dx, by + dy, 0)
		if sq and sq:getObjects():size() > 0 then
			local obj = sq:getObjects():get(0)
			E("object", {sx = sq:getX(), sy = sq:getY(), ox = try("x", function() return obj:getX() end), oy = try("y", function() return obj:getY() end),
				fromBotSquare = try("sq", function() return bot:getCurrentSquare():DistToProper(obj) end),
				botTo = try("bot", function() return bot:DistToProper(obj) end),
				objTo = try("obj", function() return obj:getSquare():DistToProper(bot) end),
				sqTo = try("sqsq", function() return bot:getCurrentSquare():DistToProper(sq) end)})
			rows = rows + 1
		end
	end end
	E("count", {rows = rows})
end)
if not ok then E("error", {err = tostring(err):sub(1, 200)}) end
