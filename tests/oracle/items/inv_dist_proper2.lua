-- Probe (TRASH-TAKE): `DistToProper` with a character that stands off the middle of its square: square to character, character to object, character to square.
local ctx = ...
local function E(tag, t) t = t or {} t.tag = tag ctx.emit(t) end
local bot = ctx.player()
local ok, err = pcall(function()
	local bx, by = math.floor(bot:getX()), math.floor(bot:getY())
	local cell = getCell()
	local function try(label, f) local good, v = pcall(f) return tostring(good and v or ("ERR " .. tostring(v):sub(1, 40))) end
	for _, off in ipairs({{0.1, 0.1}, {0.9, 0.9}, {0.1, 0.9}, {0.5, 0.5}}) do
		local p = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), bx + off[1], by + off[2], 0)
		for _, d in ipairs({{0, 0}, {2, 0}, {0, 3}, {-2, 2}, {3, 4}}) do
			local sq = cell:getGridSquare(bx + d[1], by + d[2], 0)
			if sq and sq:getObjects():size() > 0 then
				local obj = sq:getObjects():get(0)
				E("row", {px = p:getX(), py = p:getY(), d = d[1] .. "," .. d[2],
					sqToPlayer = try("a", function() return sq:DistToProper(p) end),
					playerToObj = try("b", function() return p:DistToProper(obj) end),
					playerToSq = try("c", function() return p:DistToProper(sq) end),
					sqToSq = try("d", function() return p:getCurrentSquare():DistToProper(sq) end),
					objX = try("e", function() return obj:getX() .. "," .. obj:getY() end)})
			end
		end
	end
end)
if not ok then E("error", {err = tostring(err):sub(1, 200)}) end
