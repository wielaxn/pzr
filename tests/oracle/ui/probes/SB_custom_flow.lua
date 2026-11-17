-- context: menu
-- The custom sandbox path of the new-game screens in the stock client: the Custom Sandbox panel of the solo screen is chosen, then NEXT is pressed on whatever screen is up
-- and the screens that are visible are noted at each step (which screen follows which), with the game mode. Rows: sb_step, sb_end. Public Lua API only.
local function S(v) if v == nil then return "nil" end return tostring(v) end
P.wait(60)
local solo = MainScreen.instance.soloScreen
ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
solo:setVisible(true)
P.wait(30)
local custom
for i, panel in ipairs(solo.panels) do if S(panel.name or panel.title) == "Custom Sandbox" then custom = i end end
local panel = solo.panels[custom or 5]
P.mouse(panel:getAbsoluteX() + 100, panel:getAbsoluteY() + 100)
P.wait(10)
P.click(1)
P.wait(20)
P.emit("sb_step", { step = 0, ups = "solo selected", custom = S(custom), mode = S(getWorld():getGameMode()) })
local function visible()
	local main = MainScreen.instance
	local t = {}
	local function add(name, s) if s and s.getIsVisible and s:getIsVisible() then t[#t + 1] = name end end
	add("solo", main.soloScreen) add("sand", main.sandOptions) add("world", WorldSelect and WorldSelect.instance) add("map", MapSpawnSelect and MapSpawnSelect.instance)
	add("prof", main.charCreationProfession) add("charmain", main.charCreationMain)
	return table.concat(t, ",")
end
solo:clickPlay()
for step = 1, 12 do
	P.wait(30)
	local ups = visible()
	P.emit("sb_step", { step = step, ups = ups, mode = S(getWorld():getGameMode()), sandOptions = S(MainScreen.instance.sandOptions ~= nil) })
	if ups == "" then break end
	local main = MainScreen.instance
	local function press(screen)
		if screen and screen.getIsVisible and screen:getIsVisible() then screen:onOptionMouseDown({ internal = "NEXT" }) return true end
	end
	if main.sandOptions and main.sandOptions:getIsVisible() then P.shot("sandbox_screen_" .. step) main.sandOptions:onOptionMouseDown({ internal = "PLAY" })
	elseif not press(WorldSelect and WorldSelect.instance) then
		if not press(MapSpawnSelect and MapSpawnSelect.instance) then
			if not press(main.charCreationProfession) then press(main.charCreationMain) end
		end
	end
end
P.emit("sb_end", { ups = visible() })
