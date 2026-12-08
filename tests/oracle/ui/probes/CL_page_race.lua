-- context: world
-- Loot page race (task BUG-CONTAINER-LIST-3, implementer 2026-11-21; NOT RUN: no stock client in that task).
-- Question: does the stock's loot page, which updates at most ten times a second, keep a stale list when the character changes square AND turns inside one tick and is back on the
-- first square at the next tick? Ours does (crates/apps/client/tests/container_walk.rs, `a_square_change_that_comes_with_a_change_of_facing_...`): the page's last square stays the first
-- square while the list is the other square's, until the next change of square or facing.
-- Scene: the shelves pair at (10680, 9876) and (10681, 9876): square A (10680, 9877) lists them, square B (10680, 9878) lists none. Public Lua API only.
-- Rows `trial`: key (the movement key pressed for one update while the character is put on B; `none` for no key), delay (frames after a tick before the move, 0 to 5),
-- ticks_seen (the page's update ran this many times), right_after (frames on A until the page's list equals the rule's list; -1 for never within 120), last_square (the page's last
-- square when it ended), facing_before and facing_after.
local player = getSpecificPlayer(0)
local ui = UIManager.getUI()
for i = 0, ui:size() - 1 do
	local t = ui:get(i):getTable()
	if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
end
P.wait(60)
if not getPlayerLoot(0) then createPlayerData(0) end
local page = getPlayerLoot(0)
page:setVisible(true)
page:setPinned()

local A, B = { 10680, 9877 }, { 10680, 9878 }
local ticks = 0
local original = page.update
page.update = function(self, ...)
	ticks = ticks + 1
	return original(self, ...)
end

local function put(square)
	player:setX(square[1] + 0.5)
	player:setY(square[2] + 0.5)
	player:setLx(square[1] + 0.5)
	player:setLy(square[2] + 0.5)
end

local function listed()
	local out = {}
	for _, b in ipairs(page.backpacks) do
		local parent = b.inventory:getParent()
		local sq = parent and parent:getSquare()
		if sq then out[#out + 1] = b.inventory:getType() .. "@" .. sq:getX() .. "," .. sq:getY() end
	end
	return table.concat(out, ";")
end

local function rule()
	local here = player:getCurrentSquare()
	local out = {}
	for dy = -1, 1 do
		for dx = -1, 1 do
			local sq = getCell():getGridSquare(here:getX() + dx, here:getY() + dy, here:getZ())
			if sq and (sq == here or here:canReachTo(sq)) then
				local objects = sq:getObjects()
				for i = 0, objects:size() - 1 do
					local o = objects:get(i)
					for n = 0, o:getContainerCount() - 1 do out[#out + 1] = o:getContainerByIndex(n):getType() .. "@" .. sq:getX() .. "," .. sq:getY() end
				end
			end
		end
	end
	return table.concat(out, ";")
end

local function waitForTick()
	local seen = ticks
	while ticks == seen do P.wait(1) end
end

put(A)
P.wait(120)
for _, key in ipairs({ "none", "W", "A", "S", "D" }) do
	for delay = 0, 5 do
		put(A)
		P.wait(40)
		waitForTick()
		P.wait(delay)
		local facing_before = tostring(player:getDir())
		put(B)
		if key ~= "none" then P.keydown(key) end
		P.wait(1)
		if key ~= "none" then P.keyup(key) end
		local seen = ticks
		waitForTick()
		local facing_after = tostring(player:getDir())
		put(A)
		local right_after = -1
		for frame = 1, 120 do
			P.wait(1)
			if listed() == rule() then right_after = frame break end
		end
		local last = page.lastSquare
		P.emit("trial", {
			key = key, delay = delay, ticks_seen = ticks - seen, right_after = right_after,
			last_square = last and (last:getX() .. "," .. last:getY()) or "nil",
			facing_before = facing_before, facing_after = facing_after,
		})
	end
end
P.emit("done", {})
