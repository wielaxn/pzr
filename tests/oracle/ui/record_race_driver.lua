-- Driver of the recorder's race test (task BUG-CONTAINER-LIST-4, 2026-11-21): it plays the creation screens of the client's menu to a new game by the frame count, so that a recorded session
-- starts the same way when it is played again. Public Lua API only.
local START_AT = 30
local PRESS_EVERY = 20
local PRESSES = 12

local function start_solo()
	local solo = MainScreen.instance.soloScreen
	ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
	solo:setVisible(true)
	solo:onItemClick(solo.panels[1], 0, 0)
	solo:clickPlay()
end

local function press_next()
	local main = MainScreen.instance
	local function press(screen)
		if screen and screen.getIsVisible and screen:getIsVisible() then
			screen:onOptionMouseDown({ internal = "NEXT" })
			return true
		end
	end
	if press(WorldSelect and WorldSelect.instance) then return end
	if main.sandOptions and main.sandOptions:getIsVisible() then main.sandOptions:onOptionMouseDown({ internal = "PLAY" }) return end
	if press(MapSpawnSelect and MapSpawnSelect.instance) then return end
	if press(main.charCreationProfession) then return end
	press(main.charCreationMain)
end

local frames, presses, started = 0, 0, false
Events.OnFETick.Add(function()
	frames = frames + 1
	if not started and frames == START_AT then
		start_solo()
		started = true
	elseif started and frames % PRESS_EVERY == 0 and presses < PRESSES then
		press_next()
		presses = presses + 1
	end
end)

-- The race of the loot page (QUESTIONS sim.world.container.list.005): the character is put on a square that lists the shelves pair of the map, then for a few updates on the next square, and
-- back, in cycles whose stay on the next square starts one update later each time (six phases of the page's period). The test gives a key press at the update the character is put on the
-- next square, which turns it (it counts the updates the same way: one for each frame).
local A = { 10680.5, 9877.5 }
local B = { 10680.5, 9878.5 }
local OPEN_PAGE_AT = 100
local FIRST_CYCLE_AT = 300
local CYCLE = 60
local AWAY_UPDATES = 4
local armed, ticks = false, 0
Events.OnCreatePlayer.Add(function() armed, ticks = true, 0 end)

local function put(square)
	local player = getSpecificPlayer(0)
	player:setX(square[1])
	player:setY(square[2])
	if player.setLx then player:setLx(square[1]) player:setLy(square[2]) end
end

Events.OnTick.Add(function()
	if not armed then return end
	ticks = ticks + 1
	if ticks == OPEN_PAGE_AT then
		local page = getPlayerLoot(0)
		page:setVisible(true)
		page:setPinned()
	end
	if ticks < FIRST_CYCLE_AT then return end
	local cycle = math.floor((ticks - FIRST_CYCLE_AT) / CYCLE)
	local at = (ticks - FIRST_CYCLE_AT) % CYCLE
	local leaves = 30 + cycle % 6
	if at == 0 then put(A) end
	if at == leaves then put(B) end
	if at == leaves + AWAY_UPDATES then put(A) end
end)
