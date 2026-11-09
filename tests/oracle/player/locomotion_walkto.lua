-- Walk-to by the shipped timed action (spec/sim/player-locomotion.md PL-P): the speed along a path, where the player stops, whether the run key held changes the gait,
-- and the cancel by a movement key. Open field of lib.lua CENTRE, targets 12 tiles away on the north and east arms.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local cell = getCell()

local function stand(x, y)
	Pz.tpHold(x, y, 0, 60, 6)
	Pz.wait(60)
	M.quiet(false)
	p:getStats():set(CharacterStat.ENDURANCE, 1.0)
	Pz.tpHold(x, y, 0, 15, 6)
	Pz.wait(10)
end

local function walkTo(tag, tx, ty, keys, cancelAfter)
	stand(C.x, C.y)
	local sq = cell:getGridSquare(math.floor(tx), math.floor(ty), 0)
	Pz.rec(tag)
	Pz.wait(10)
	Pz.log({ ev = "walkto_begin", tag = tag, from_x = p:getX(), from_y = p:getY(), tx = tx, ty = ty })
	ISTimedActionQueue.add(ISWalkToTimedAction:new(p, sq))
	if keys then M.hold(keys, true) end
	local n0 = Pz.n()
	local queue = ISTimedActionQueue.getTimedActionQueue(p)
	while #queue.queue > 0 and Pz.n() - n0 < 1200 do
		Pz.wait(1)
		if cancelAfter and Pz.n() - n0 == cancelAfter then M.hold({ "d" }, true) Pz.wait(20) M.release({ "d" }) end
	end
	if keys then M.release(keys) end
	Pz.wait(40)
	Pz.log({ ev = "walkto_end", tag = tag, x = p:getX(), y = p:getY(), updates = Pz.n() - n0, state = Pz.call(p, "getCurrentStateName"), running = Pz.call(p, "isRunning") })
	Pz.rec(nil)
end

walkTo("walkto_north_walk", C.x, C.y - 12, nil)
walkTo("walkto_north_run", C.x, C.y - 12, { "shift" })
walkTo("walkto_north_sprint", C.x, C.y - 12, { "alt" })
walkTo("walkto_east_walk", C.x + 5, C.y + 5, nil)
walkTo("walkto_cancel_key", C.x, C.y - 12, nil, 120)
if not Pz.suite then Pz.done() end
