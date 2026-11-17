-- The player's path follower (spec/sim/player-locomotion.md PL-P1, timed-actions TA26): where the player stops, how long it takes, what a walk to a place with no route,
-- through a door or past a new obstacle does, and what a movement key does, all by the shipped `ISWalkToTimedAction`. Open field of lib.lua CENTRE. Every walk is recorded
-- under its tag (one player row per update); events: walkto_begin, act (the first updates and every 20th: position, the queue's length, the behaviour's answers), walkto_end.
-- The first run of this probe found that after one walk had ended every later request answered Failed at its third update when the player was put back by a teleport
-- between the walks; the walks of the first part therefore chain from where the last one ended and never teleport, and the second part teleports once to check.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label walkto --script tests/oracle/motion/walkto.lua --seconds 1500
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
-- the plain field, chained
walk("e6", CX + 6, CY)
walk("w6", CX, CY)
walk("e1", CX + 1, CY)
walk("e1_back", CX, CY)
walk("same", CX, CY)
-- a walk stopped from outside: the queue is cleared while the player walks
walk("clear_mid", CX + 10, CY, nil, nil, 400, nil, function(k) if k == 60 then ISTimedActionQueue.clear(p) end end)
walk("after_clear", CX, CY)
-- a closed door in the west edge of a room (target inside) and an open one; the walls of the room are climbable
walk("door_closed", CX + 8, CY, nil, nil, 900, function() cleanup() room(CX + 8, CY, false) end)
walk("door_closed_back", CX, CY, nil, nil, 900)
walk("door_open", CX + 8, CY, nil, nil, 900, function() cleanup() room(CX + 8, CY, true) end)
walk("door_open_back", CX, CY, nil, nil, 900)
-- a row of blocked squares across the way before the walk, and one built across the way while the player walks
walk("detour", CX + 8, CY, nil, nil, 900, function() cleanup() for dy = -2, 2 do block(CX + 4, CY + dy) end end)
walk("detour_back", CX, CY, nil, nil, 900)
walk("repath_block", CX + 10, CY, nil, nil, 1200, function() cleanup() end, function(k)
	if k == 40 then for dy = -2, 2 do block(CX + 5, CY + dy) end end
end)
walk("repath_back", CX, CY, nil, nil, 1200)
-- a movement key stops the walk
walk("cancel_key", CX, CY - 10, nil, 60)
walk("after_cancel", CX, CY)
-- the target square holds a full-square piece: no route (last: a later walk of an earlier run went wrong after a walk that failed)
walk("blocked_target", CX + 6, CY, nil, nil, 400, function() cleanup() block(CX + 6, CY) end)
cleanup()
Pz.done()
