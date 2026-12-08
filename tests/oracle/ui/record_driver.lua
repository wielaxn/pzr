-- Driver of the recorder's tests (task BUG-CONTAINER-LIST-4, 2026-11-21): it plays the creation screens of the client's menu to a new game by the frame count, so that a recorded session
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
