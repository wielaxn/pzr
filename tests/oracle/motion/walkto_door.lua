-- The player's path follower at a door of the real map (spec/sim/player-locomotion.md PL-P1; companion of walkto.lua): the walk action to a square inside a building through a
-- closed door, back out, and through the same door when it stands open. The first door of the map near the spawn that has a free square on each side (one inside a room, one
-- outside), is not locked and not barricaded. One teleport at the start, none between the walks.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label walkto_door --script tests/oracle/motion/walkto_door.lua --seconds 1500
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local cell = getCell()
local SQ = function(x, y) return cell:getGridSquare(x, y, 0) end
local px, py = math.floor(p:getX()), math.floor(p:getY())

local function sides(o, sq)
	local x, y = sq:getX(), sq:getY()
	if o:getNorth() then return SQ(x, y - 1), sq end
	return SQ(x - 1, y), sq
end

local found
for r = 0, 30 do
	for dx = -r, r do for dy = -r, r do
		if not found and math.max(math.abs(dx), math.abs(dy)) == r then
			local sq = SQ(px + dx, py + dy)
			if sq then
				local objs = sq:getObjects()
				for i = 0, objs:size() - 1 do
					local o = objs:get(i)
					if not found and instanceof(o, "IsoDoor") and not o:isLocked() and not o:isLockedByKey() and not o:isBarricaded() then
						local a, b = sides(o, sq)
						if a and b and a:isFree(false) and b:isFree(false) and ((a:getRoom() == nil) ~= (b:getRoom() == nil)) then
							local out, inn = a, b
							if a:getRoom() ~= nil then out, inn = b, a end
							found = { door = o, out = out, inn = inn, north = o:getNorth(), open = o:IsOpen() }
						end
					end
				end
			end
		end
	end end
end
if not found then Pz.log({ ev = "no_door" }) Pz.done() return end
Pz.log({ ev = "door_found", dx = found.door:getX(), dy = found.door:getY(), north = found.north, open = found.open, out_x = found.out:getX(), out_y = found.out:getY(),
	in_x = found.inn:getX(), in_y = found.inn:getY(), sprite = found.door:getSprite() and found.door:getSprite():getName() or "?" })

local function walk(tag, tx, ty, cap)
	Pz.rec(tag)
	Pz.wait(10)
	Pz.log({ ev = "walkto_begin", tag = tag, from_x = p:getX(), from_y = p:getY(), tx = tx, ty = ty, door_open = found.door:IsOpen() })
	local n0 = Pz.n()
	ISTimedActionQueue.add(ISWalkToTimedAction:new(p, SQ(tx, ty)))
	local queue = ISTimedActionQueue.getTimedActionQueue(p)
	local pfa = Pz.call(p, "getPathFindBehavior2")
	while #queue.queue > 0 and Pz.n() - n0 < (cap or 900) do
		Pz.wait(1)
		local k = Pz.n() - n0
		Pz.log({ ev = "act", tag = tag, k = k, x = p:getX(), y = p:getY(), q = #queue.queue, hasPath = Pz.call(p, "hasPath"), should = Pz.call(pfa, "shouldBeMoving"),
			plen = Pz.call(pfa, "getPathLength"), st = Pz.call(p, "getCurrentStateName"), moving = Pz.call(p, "isMoving"), door_open = found.door:IsOpen() })
	end
	Pz.log({ ev = "walkto_end", tag = tag, x = p:getX(), y = p:getY(), updates = Pz.n() - n0, queue = #queue.queue, door_open = found.door:IsOpen(),
		dist = math.sqrt((p:getX() - (tx + 0.5)) ^ 2 + (p:getY() - (ty + 0.5)) ^ 2) })
	Pz.wait(40)
	if #queue.queue > 0 then ISTimedActionQueue.clear(p) end
	Pz.rec(nil)
end

local ox, oy = found.out:getX(), found.out:getY()
local ix, iy = found.inn:getX(), found.inn:getY()
-- the farthest square on the line out from the door that can be walked to straight (up to 6 squares from the square outside the door)
local ux, uy = ox - ix, oy - iy
local far, prev = 0, found.out
for d = 1, 6 do
	local sq = SQ(ox + ux * d, oy + uy * d)
	if not (sq and sq:isFree(false) and not sq:isBlockedTo(prev)) then break end
	far, prev = d, sq
end
local fx, fy = ox + ux * far, oy + uy * far
Pz.log({ ev = "far_square", far = far, fx = fx, fy = fy })
Pz.tpHold(ox + 0.5, oy + 0.5, 0, 90, 6)
Pz.wait(60)
M.quiet(false)
if found.door:IsOpen() then Pz.call(found.door, "ToggleDoorSilent") Pz.wait(10) end
walk("to_far", fx, fy)
walk("in_far_closed", ix, iy)
walk("out_far_after", fx, fy)
if found.door:IsOpen() then Pz.call(found.door, "ToggleDoorSilent") Pz.wait(10) end
walk("in_far_closed_again", ix, iy)
Pz.done()
