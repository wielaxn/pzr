-- Routes of more than one leg for the player's path follower (spec/sim/player-locomotion.md PL-P7): the shipped `ISWalkToTimedAction` over the real map near the middle of
-- the open field of lib.lua CENTRE, where something stands between the player and a target ten squares east, so the route has corners; every walk is recorded under its tag
-- (one player row per update; events walkto_begin, act, walkto_end), chained with no teleport between the walks (see walkto.lua).
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label walkto_route --script tests/oracle/motion/walkto_route.lua --seconds 1500
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
local cell = getCell()
local CX, CY = math.floor(C.x), math.floor(C.y)
local SQ = function(x, y) return cell:getGridSquare(x, y, 0) end

local base = {}
local X0, X1, Y0, Y1 = -4, 16, -12, 12
for dx = X0, X1 do for dy = Y0, Y1 do local s = SQ(CX + dx, CY + dy) base[dx .. "," .. dy] = s and s:getObjects():size() or 0 end end
local function cleanup()
	for dx = X0, X1 do for dy = Y0, Y1 do
		local s = SQ(CX + dx, CY + dy)
		if s then
			local objs = s:getObjects()
			for i = objs:size() - 1, base[dx .. "," .. dy], -1 do Pz.call(s, "transmitRemoveItemFromSquare", objs:get(i)) end
			Pz.call(s, "RecalcAllWithNeighbours", true)
		end
	end end
end
local function wall(x, y, north)
	local s = SQ(x, y)
	local w = IsoThumpable.new(cell, s, north and "walls_exterior_wooden_01_25" or "walls_exterior_wooden_01_24", north, {})
	w:setCanBarricade(false) w:setMaxHealth(100000) w:setHealth(100000) w:setIsThumpable(true)
	s:AddSpecialObject(w) s:RecalcAllWithNeighbours(true)
end
local function door(x, y, open)
	local s = SQ(x, y)
	local d = IsoDoor.new(cell, s, getSprite("fixtures_doors_01_0"), false)
	s:AddSpecialObject(d)
	d:setLocked(false) d:setLockedByKey(false)
	if open and not d:IsOpen() then Pz.call(d, "ToggleDoorSilent") end
	if not open and d:IsOpen() then Pz.call(d, "ToggleDoorSilent") end
	s:RecalcAllWithNeighbours(true)
	return d
end
-- a one-square room on square (x, y): walls on its four edges; the west edge is a door when doorOpen is not nil
local function room(x, y, doorOpen)
	wall(x, y, true)
	wall(x, y + 1, true)
	wall(x + 1, y, false)
	if doorOpen == nil then wall(x, y, false) return nil end
	return door(x, y, doorOpen)
end

local function stand()
	cleanup()
	Pz.tpHold(C.x, C.y, 0, 60, 6)
	Pz.wait(30)
	M.quiet(false)
	p:getStats():set(CharacterStat.ENDURANCE, 1.0)
	Pz.tpHold(C.x, C.y, 0, 15, 6)
	Pz.wait(10)
end

local function dist(tx, ty) return math.sqrt((p:getX() - (tx + 0.5)) ^ 2 + (p:getY() - (ty + 0.5)) ^ 2) end

-- the shipped walk action to square (tx, ty) from where the player is; keys held while it runs; cancelAfter: updates after which a movement key is pressed for 20 updates;
-- hook(k) runs before each update of the wait loop; setup() before the action is queued
local function walk(tag, tx, ty, keys, cancelAfter, cap, setup, hook)
	if setup then setup() Pz.wait(5) end
	Pz.rec(tag)
	Pz.wait(10)
	Pz.log({ ev = "walkto_begin", tag = tag, from_x = p:getX(), from_y = p:getY(), tx = tx, ty = ty })
	local n0 = Pz.n()
	ISTimedActionQueue.add(ISWalkToTimedAction:new(p, SQ(tx, ty)))
	if keys then M.hold(keys, true) end
	local queue = ISTimedActionQueue.getTimedActionQueue(p)
	local pfa = Pz.call(p, "getPathFindBehavior2")
	while #queue.queue > 0 and Pz.n() - n0 < (cap or 1200) do
		Pz.wait(1)
		local k = Pz.n() - n0
		if hook then hook(k) end
		if true then
			Pz.log({ ev = "act", tag = tag, k = k, x = p:getX(), y = p:getY(), q = #queue.queue, hasPath = Pz.call(p, "hasPath"), should = Pz.call(pfa, "shouldBeMoving"),
				started = Pz.call(pfa, "hasStartedMoving"), plen = Pz.call(pfa, "getPathLength"), st = Pz.call(p, "getCurrentStateName"), moving = Pz.call(p, "isMoving"),
				strafe = Pz.call(pfa, "isStrafing"), cancelled = Pz.call(pfa, "getIsCancelled"), run = Pz.call(p, "isRunning") })
		end
		if cancelAfter and k == cancelAfter then M.hold({ "d" }, true) Pz.wait(20) M.release({ "d" }) end
	end
	local ended = Pz.n() - n0
	if keys then M.release(keys) end
	Pz.log({ ev = "walkto_end", tag = tag, x = p:getX(), y = p:getY(), updates = ended, queue = #queue.queue, dist = dist(tx, ty), state = Pz.call(p, "getCurrentStateName"),
		running = Pz.call(p, "isRunning"), moving = Pz.call(p, "isMoving") })
	for k = 1, 40 do
		Pz.wait(1)
		if k == 1 or k == 5 or k == 20 or k == 40 then
			Pz.log({ ev = "walkto_after", tag = tag, k = k, x = p:getX(), y = p:getY(), moving = Pz.call(p, "isMoving"), st = Pz.call(p, "getCurrentStateName") })
		end
	end
	if #queue.queue > 0 then ISTimedActionQueue.clear(p) end
	Pz.rec(nil)
end

-- a square the player cannot enter: a full-square piece of the player's own building
local function block(x, y)
	local s = SQ(x, y)
	local o = IsoThumpable.new(cell, s, "walls_exterior_wooden_01_27", false, {})
	o:setBlockAllTheSquare(true) o:setCorner(false)
	s:AddSpecialObject(o) s:RecalcAllWithNeighbours(true)
end

stand()
-- routes of more than one leg on the real map near the centre of the field (a detour round something that stands between the player and the target)
walk("route_e10", CX + 10, CY)
walk("route_w10", CX, CY)
walk("route_e10s3", CX + 10, CY + 3)
walk("route_n6", CX + 10, CY - 3)
walk("route_back", CX - 8, CY + 8)
walk("route_ne", CX + 2, CY - 9)
Pz.done()
