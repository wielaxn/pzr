-- Player collision probes (spec/sim/player-collision.md): where the walking, running and sprinting player stops against a wall at different approach
-- angles and lateral offsets, whether a diagonal step can pass the end of a wall, and what happens when the player walks into or stands inside a
-- zombie that cannot move. Places on the stock map near the solo spawn (see tests/oracle/motion/terrain2.lua for the house).
-- Run: python3 tools/oracle/client_motion.py --accept-tos --label player-collide --script tests/oracle/player/locomotion_collide.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local SETTLE = 60
local EAST, WEST, NORTH, SOUTH = { "s", "d" }, { "w", "a" }, { "w", "d" }, { "s", "a" }
local SE, SW, NE, NW = { "s" }, { "a" }, { "d" }, { "w" }
local GAITS = { walk = {}, run = { "shift" }, sprint = { "alt" } }

local function joined(...)
	local out = {}
	for _, list in ipairs({ ... }) do for _, k in ipairs(list) do out[#out + 1] = k end end
	return out
end

local function alive()
	if not M.upright() then Pz.log({ ev = "player_down", state = Pz.call(p, "getCurrentStateName") }) return false end
	return true
end

local function stand(x, y)
	Pz.tpHold(x, y, 0, 60, 6)
	Pz.wait(SETTLE)
	M.quiet(false)
	Pz.tpHold(x, y, 0, 15, 6)
	Pz.wait(10)
end

local function push(tag, keys, updates, after)
	Pz.rec(tag)
	Pz.wait(10)
	Pz.log({ ev = "push", tag = tag, keys = table.concat(keys, "+"), x = p:getX(), y = p:getY() })
	M.hold(keys, true)
	Pz.wait(updates)
	M.release(keys)
	Pz.wait(after or 80)
	Pz.log({ ev = "push_end", tag = tag, x = p:getX(), y = p:getY(), state = Pz.call(p, "getCurrentStateName") })
	Pz.rec(nil)
end

-- ---------------------------------------------------------------- A. stop distance at the west face of the wall at x = 10725 (inside the room, y 10271)
local WALL_X = 10725
local function wallStops()
	local lateral = { 0.1, 0.5, 0.9 }
	for _, off in ipairs(lateral) do
		for _, name in ipairs({ "walk", "run", "sprint" }) do
			if not alive() then return end
			stand(10720.5, 10271 + off)
			push("wallE_" .. name .. "_off" .. math.floor(off * 10), joined(GAITS[name], EAST), 150, 200)
		end
	end
	local angles = { { "SE", SE }, { "NE", NE }, { "S_slide", SOUTH }, { "N_slide", NORTH } }
	for _, a in ipairs(angles) do
		for _, name in ipairs({ "walk", "run" }) do
			if not alive() then return end
			stand(10721.5, 10271.5)
			push("wallA_" .. a[1] .. "_" .. name, joined(GAITS[name], a[2]), 150, 120)
		end
	end
end

-- ---------------------------------------------------------------- B. the end of a wall: find a wall that ends in the open and step diagonally past its end
local function isOpenEdge(a, b)
	return a and b and a:isFree(false) and b:isFree(false) and not a:isBlockedTo(b)
end

local function findWallEnd()
	local cell = getCell()
	for x = 10700, 10740 do
		for y = 10250, 10290 do
			local s, e = cell:getGridSquare(x, y, 0), cell:getGridSquare(x + 1, y, 0)
			local n, ne = cell:getGridSquare(x, y - 1, 0), cell:getGridSquare(x + 1, y - 1, 0)
			if s and e and n and ne and s:isFree(false) and e:isFree(false) and n:isFree(false) and ne:isFree(false)
				and s:isBlockedTo(e) and not n:isBlockedTo(ne) and not n:isBlockedTo(s) and not ne:isBlockedTo(e) then
				return x, y
			end
		end
	end
	return nil
end

local function cornerCut()
	local x, y = findWallEnd()
	if not x then Pz.log({ ev = "no_wall_end" }) return end
	local cell = getCell()
	local s, e, n, ne = cell:getGridSquare(x, y, 0), cell:getGridSquare(x + 1, y, 0), cell:getGridSquare(x, y - 1, 0), cell:getGridSquare(x + 1, y - 1, 0)
	Pz.log({ ev = "wall_end", x = x, y = y, s_to_e_blocked = s:isBlockedTo(e), n_to_s = n:isBlockedTo(s), ne_to_e = ne:isBlockedTo(e), ne_to_s_diag = ne:isBlockedTo(s),
		n_to_ne = n:isBlockedTo(ne) })
	-- the wall piece is the east edge of (x, y); its north end is the point (x + 1, y). Start in the north-east square, walk south-west through the point.
	for _, off in ipairs({ -0.2, 0, 0.2 }) do
		for _, name in ipairs({ "walk", "run" }) do
			if not alive() then return end
			stand(x + 1.5 + off, y - 0.5 + off * 0 )
			push("corner_sw_" .. name .. "_o" .. math.floor((off + 0.3) * 10), joined(GAITS[name], SW), 120, 120)
		end
	end
	-- the same point from the south-west square walking north-east
	for _, name in ipairs({ "walk", "run" }) do
		if not alive() then return end
		stand(x + 0.5, y + 0.5)
		push("corner_ne_" .. name, joined(GAITS[name], NE), 120, 120)
	end
end

-- ---------------------------------------------------------------- B2. a closed door (north edge of the square 10722, 10275; the door's state is never read in the script:
-- reading it resumed the script thread from inside itself in the earlier terrain run). The player comes from the north and walks, runs and sprints south into it.
local function doorProbe()
	for _, name in ipairs({ "walk", "run", "sprint" }) do
		if not alive() then return end
		stand(10722.5, 10272.5)
		push("door_closed_" .. name, joined(GAITS[name], SOUTH), 150, 200)
	end
end

-- ---------------------------------------------------------------- C. a zombie that cannot move: walk into it, and stand inside it
local function dummyZombie(x, y)
	Pz.clearZombies()
	local z = Pz.addZombie(x, y, 0, "Generic01", false)
	if not z then Pz.log({ ev = "no_zombie" }) return nil end
	Pz.call(z, "setUseless", true)
	Pz.call(z, "setCanWalk", false)
	Pz.track({ z })
	return z
end

local function zombieContact()
	for _, name in ipairs({ "walk", "run", "sprint" }) do
		if not alive() then return end
		Pz.tpHold(C.x, C.y, 0, 60) Pz.wait(SETTLE) M.quiet(false)
		Pz.tpHold(C.x, C.y, 0, 15) Pz.wait(10)
		local z = dummyZombie(C.x + 4, C.y)
		if z then
			Pz.wait(30)
			push("zbump_" .. name, joined(GAITS[name], EAST), 200, 200)
			Pz.log({ ev = "zbump_end", name = name, zx = z:getX(), zy = z:getY() })
		end
	end
	-- overlap relaxation: the zombie placed at 0.15 and 0.30 tiles from the standing player
	for _, gap in ipairs({ 0.15, 0.30, 0.45 }) do
		if not alive() then return end
		Pz.tpHold(C.x, C.y, 0, 60) Pz.wait(SETTLE) M.quiet(false)
		Pz.tpHold(C.x, C.y, 0, 15) Pz.wait(10)
		local z = dummyZombie(C.x + gap, C.y)
		if z then
			Pz.rec("zoverlap_" .. math.floor(gap * 100))
			Pz.wait(90)
			Pz.rec(nil)
			Pz.log({ ev = "zoverlap_end", gap = gap, px = p:getX(), py = p:getY(), zx = z:getX(), zy = z:getY() })
		end
	end
	Pz.clearZombies()
end

if not alive() then return end
wallStops()
cornerCut()
doorProbe()
zombieContact()
if not Pz.suite then Pz.done() end
