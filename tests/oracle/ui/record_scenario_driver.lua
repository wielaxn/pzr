-- Driver of the recorder's scenario tests (task BUG-CONTAINER-LIST-4, 2026-11-21): it plays the creation screens of the client's menu to a new game by the frame count, so that a recorded session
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

-- The page is opened (pinned) at update 100 and the character is put in front of the shelves pair of the map (10680,9876 and 10681,9876) at update 300.
local OPEN_PAGE_AT = 100
local PUT_AT = 300
local armed, ticks = false, 0
Events.OnCreatePlayer.Add(function() armed, ticks = true, 0 end)
Events.OnTick.Add(function()
	if not armed then return end
	ticks = ticks + 1
	if ticks == OPEN_PAGE_AT then
		local page = getPlayerLoot(0)
		page:setVisible(true)
		page:setPinned()
	end
	if ticks == PUT_AT then
		local player = getSpecificPlayer(0)
		player:setX(10680.5)
		player:setY(9877.5)
		if player.setLx then player:setLx(10680.5) player:setLy(9877.5) end
	end
end)
