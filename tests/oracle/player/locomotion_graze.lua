-- Player collision, grazing steps (spec/QUESTIONS.md sim.player.collide.graze.001): how close to a wall's line the stock player gets when it is
-- pressed into the wall and then holds a key along it (the body turns from facing the wall to facing along it), and when the keys wiggle.
-- Walls of the stock map near the solo spawn's houses: a house wall and a fence, in both orientations (found by scanning the squares' edges).
-- Per edge and gait: press in 1 s then along 3 s; press in then nudge in 3 updates between 20-update slides; alternating taps of the two
-- diagonals; press in and release. The sprint presses in diagonally (a straight sprint into a wall throws the player down: client-rates O4).
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label player-graze --seconds 2400 --script tests/oracle/player/locomotion_graze.lua
-- Report: python3 tests/oracle/player/check_graze.py .local/motion/player-graze-*/mod_output.jsonl
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local SETTLE = 60
local DIR = {
	["1,0"] = { "s", "d" }, ["-1,0"] = { "w", "a" }, ["0,-1"] = { "w", "d" }, ["0,1"] = { "s", "a" },
	["1,1"] = { "s" }, ["-1,1"] = { "a" }, ["1,-1"] = { "d" }, ["-1,-1"] = { "w" },
}
local GAITS = { { "walk", {} }, { "run", { "shift" } }, { "sprint", { "alt" } } }

local function keysFor(dx, dy) return DIR[dx .. "," .. dy] end

local function joined(...)
	local out = {}
	for _, list in ipairs({ ... }) do for _, k in ipairs(list) do out[#out + 1] = k end end
	return out
end

local function sq(x, y) return getCell():getGridSquare(x, y, 0) end

local function open(x, y)
	local s = sq(x, y)
	return s ~= nil and s:isFree(false)
end

local function names(s)
	local out = {}
	local objs = s:getObjects()
	for i = 0, objs:size() - 1 do
		local spr = objs:get(i):getSprite()
		if spr and spr:getName() then out[#out + 1] = spr:getName() end
	end
	return table.concat(out, ",")
end

-- the run of blocked edges between the squares (x, y) + k * (ex, ey) and the squares one step (dx, dy) across, with free squares behind on the open side
-- the far square may be furnished (the inside of a house): only the open side has to be free
local function edgeOk(x, y, dx, dy)
	local a, b = sq(x, y), sq(x + dx, y + dy)
	if not (a and b and a:isFree(false) and a:isBlockedTo(b)) then return false end
	return open(x - dx, y - dy) and open(x - 2 * dx, y - 2 * dy)
end

local function runLength(x, y, dx, dy, ex, ey)
	local n = 0
	while edgeOk(x + ex * n, y + ey * n, dx, dy) and n < 40 do n = n + 1 end
	return n
end

local function kindOf(x, y, dx, dy, n, ex, ey)
	local m = math.floor(n / 2)
	local text = names(sq(x + ex * m, y + ey * m)) .. "," .. names(sq(x + ex * m + dx, y + ey * m + dy))
	if text:find("fenc") then return "fence" end
	if text:find("walls_") then return "wall" end
	return "other"
end

-- the first run of at least `need` blocked edges of this orientation and kind in the box
local function findEdge(kind, dx, dy, need, x0, y0, x1, y1)
	local ex, ey = math.abs(dy), math.abs(dx)
	for y = y0, y1 do
		for x = x0, x1 do
			if not edgeOk(x - ex, y - ey, dx, dy) then
				local n = runLength(x, y, dx, dy, ex, ey)
				if n >= need and kindOf(x, y, dx, dy, n, ex, ey) == kind then return { x = x, y = y, dx = dx, dy = dy, ex = ex, ey = ey, n = n } end
			end
		end
	end
	return nil
end

local function stand(x, y)
	Pz.tpHold(x, y, 0, 60, 6)
	Pz.wait(SETTLE)
	M.quiet(false)
	Pz.tpHold(x, y, 0, 15, 6)
	Pz.wait(10)
	local waited = 0
	while not M.upright() and waited < 600 do Pz.wait(10); waited = waited + 10 end
end

local function hold(keys, updates)
	M.hold(keys, true)
	Pz.wait(updates)
	M.release(keys)
end

local function sequence(name, edge, sgn, gait, steps)
	-- the player starts two squares back from the edge, level with the middle of the run
	local m = math.floor(edge.n / 2)
	local x = edge.x + edge.ex * m + 0.5 - 2 * edge.dx
	local y = edge.y + edge.ey * m + 0.5 - 2 * edge.dy
	stand(x, y)
	local line = (edge.dx == 1 and edge.x + edge.dx * 1 + edge.ex * 0) or edge.x
	local lineX = edge.dx == 1 and (edge.x + 1) or edge.x
	local lineY = edge.dy == 1 and (edge.y + 1) or edge.y
	local tag = string.format("graze_%s_%s", name, gait[1])
	Pz.rec(tag)
	Pz.wait(10)
	Pz.log({ ev = "graze", tag = tag, x = p:getX(), y = p:getY(), dx = edge.dx, dy = edge.dy, lineX = lineX, lineY = lineY, from = edge.ex * edge.x + edge.ey * edge.y,
		run_lo = (edge.ex ~= 0) and edge.x or edge.y, run_hi = ((edge.ex ~= 0) and edge.x or edge.y) + edge.n, sgn = sgn, gait = gait[1] })
	steps(gait[2])
	Pz.wait(60)
	Pz.log({ ev = "graze_end", tag = tag, x = p:getX(), y = p:getY(), state = Pz.call(p, "getCurrentStateName") })
	Pz.rec(nil)
end

local function suite(label, edge)
	-- along the longer half of the run
	local sgn = (edge.n >= 2) and 1 or 1
	local toward = { edge.dx, edge.dy }
	local alongX, alongY = edge.ex * sgn, edge.ey * sgn
	local function towardKeys(gait) -- the sprint presses in at 45 degrees (a straight sprint into a wall falls)
		if gait[1] == "sprint" then return joined(gait[2], keysFor(toward[1] + alongX, toward[2] + alongY)) end
		return joined(gait[2], keysFor(toward[1], toward[2]))
	end
	for _, gait in ipairs(GAITS) do
		local gk = gait[2]
		local inKeys = function(g) return joined(g, (gait[1] == "sprint") and keysFor(toward[1] + alongX, toward[2] + alongY) or keysFor(toward[1], toward[2])) end
		local alongKeys = function(g) return joined(g, keysFor(alongX, alongY)) end
		local d1 = function(g) return joined(g, keysFor(toward[1] + alongX, toward[2] + alongY)) end
		local d2 = function(g) return joined(g, keysFor(toward[1] - alongX, toward[2] - alongY)) end
		sequence(label .. "_along", edge, sgn, gait, function(g)
			hold(inKeys(g), 60)
			hold(alongKeys(g), 180)
		end)
		sequence(label .. "_nudge", edge, sgn, gait, function(g)
			hold(inKeys(g), 40)
			for _ = 1, 10 do
				hold(alongKeys(g), 20)
				hold(inKeys(g), 3)
			end
		end)
		sequence(label .. "_taps", edge, sgn, gait, function(g)
			for _ = 1, 15 do
				hold(d1(g), 10)
				hold(d2(g), 10)
			end
		end)
		sequence(label .. "_release", edge, sgn, gait, function(g)
			for _ = 1, 8 do
				hold(inKeys(g), 40)
				Pz.wait(30)
			end
		end)
	end
end

local BOXES = { { 10702, 10252, 10742, 10290 }, { 10610, 9260, 10650, 9300 }, { 10750, 10150, 10790, 10190 } }
-- the first run (the wall labels first) was fences only: the walls' far squares are furnished; this one asks for walls (a run of 5 is enough: the
-- sprint's slide leaves the run, the least distance is reached in the first second)
local WANTED = {
	{ "wall", 1, 0, 5, "wall_x" }, { "wall", 0, 1, 5, "wall_y" }, { "wall", -1, 0, 5, "wall_xr" }, { "wall", 0, -1, 5, "wall_yr" },
}
local found = 0
for _, want in ipairs(WANTED) do
	local edge
	for _, b in ipairs(BOXES) do
		-- the squares of the box must be loaded: stand in the middle of it first
		Pz.tpHold((b[1] + b[3]) / 2, (b[2] + b[4]) / 2, 0, 60, 6)
		Pz.wait(90)
		edge = findEdge(want[1], want[2], want[3], want[4], b[1], b[2], b[3], b[4])
		if edge then break end
	end
	if edge then
		found = found + 1
		Pz.log({ ev = "edge", label = want[5], kind = want[1], x = edge.x, y = edge.y, dx = edge.dx, dy = edge.dy, n = edge.n })
		if found <= 4 then suite(want[5], edge) end
	else
		Pz.log({ ev = "no_edge", label = want[5] })
	end
end
Pz.log({ ev = "graze_done", edges = found })
Pz.done()
