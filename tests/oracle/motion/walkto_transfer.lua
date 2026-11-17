-- A transfer out of a container six squares away (spec/sim/timed-actions.md TA26, TA30; world-containers WC26): what the shipped transfer action does with no walk before it, and the
-- shipped walk-to-container helper followed by the transfer (what the inventory pane's double click queues). A street bin of the real map, the player six squares away on open ground.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label walkto_transfer --script tests/oracle/motion/walkto_transfer.lua --seconds 1500
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local cell = getCell()
local BIN = { x = 10680, y = 10248 }
Pz.tpHold(BIN.x - 5.5, BIN.y + 0.5, 0, 90, 6)
Pz.wait(60)
M.quiet(false)
local sq = cell:getGridSquare(BIN.x, BIN.y, 0)
local box
for i = 0, sq:getObjects():size() - 1 do
	local o = sq:getObjects():get(i)
	for n = 0, o:getContainerCount() - 1 do if o:getContainerByIndex(n):getType() == "bin" then box = o:getContainerByIndex(n) end end
end
Pz.log({ ev = "box", found = box ~= nil, items = box and box:getItems():size() or -1, px = p:getX(), py = p:getY() })
if not box then Pz.done() return end
local function queueTypes()
	local q = ISTimedActionQueue.getTimedActionQueue(p).queue
	local t = {}
	for _, a in ipairs(q) do t[#t + 1] = tostring(a.Type) end
	return table.concat(t, ",")
end
local function trial(tag, setup, cap)
	if box:getItems():size() == 0 then return end
	local item = box:getItems():get(0)
	Pz.rec(tag)
	Pz.wait(10)
	local n0 = Pz.n()
	local before = box:getItems():size()
	setup(item)
	local done
	for k = 1, cap do
		Pz.wait(1)
		if k <= 6 or k % 20 == 0 or #ISTimedActionQueue.getTimedActionQueue(p).queue == 0 then
			Pz.log({ ev = "x", tag = tag, k = k, q = queueTypes(), x = p:getX(), y = p:getY(), inInv = p:getInventory():contains(item), box = box:getItems():size() })
		end
		if #ISTimedActionQueue.getTimedActionQueue(p).queue == 0 then done = k break end
	end
	Pz.log({ ev = "xend", tag = tag, k = done or -1, before = before, after = box:getItems():size(), inInv = p:getInventory():contains(item), x = p:getX(), y = p:getY() })
	Pz.wait(30)
	ISTimedActionQueue.clear(p)
	Pz.rec(nil)
end
trial("no_walk", function(item) ISTimedActionQueue.add(ISInventoryTransferAction:new(p, item, box, p:getInventory())) end, 400)
Pz.tpHold(BIN.x - 5.5, BIN.y + 0.5, 0, 30, 6)
Pz.wait(30)
trial("with_walk", function(item)
	luautils.walkToContainer(box, 0)
	ISTimedActionQueue.add(ISInventoryTransferAction:new(p, item, box, p:getInventory()))
end, 800)
Pz.done()
