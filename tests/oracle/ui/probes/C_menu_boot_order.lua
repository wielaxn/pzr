-- context: menu
-- Spec: spec/ui/boot-and-flow.md B1, B3, B6, B24. Single purpose: the flow flags and version facts visible at the main menu.
-- The census (census|1) already records the first firing of OnGameBoot / OnLoadSoundBanks / OnMainMenuEnter / OnGameStateEnter with frame numbers;
-- this probe adds the values the census cannot give.
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return "ERR" end
local core = getCore()
P.emit("menu_flags", {
	ingame = try(isIngameState),
	paused = try(isGamePaused),
	speed = try(getGameSpeed),
	default_options = try(function() return core:isDefaultOptions() end),
	version = try(function() return core:getVersion() end),
	version_number = try(function() return core:getVersionNumber() end),
	game_and_build = try(function() return core:getGameAndBuildVersion() end),
	major = try(function() return core:getGameVersion():getMajor() end),
	minor = try(function() return core:getGameVersion():getMinor() end),
	game_mode = try(function() return tostring(core:getGameMode()) end),
	screen_w = try(function() return core:getScreenWidth() end),
	screen_h = try(function() return core:getScreenHeight() end),
	ts_ms = try(getTimestampMs),
	player = (getPlayer() ~= nil),
	mods_enabled = try(function() return core:getOptionModsEnabled() end),
	render_event_probe = "see C_menu_frame_events",
})
local ls = try(getLatestSave)
local lines = {}
if type(ls) == "table" then for i = 1, #ls do lines[i] = ls[i] end end
P.emit("latest_save", { n = #lines, lines = lines })
-- MainScreenState instance exists at the menu
P.emit("main_screen", { instance = (MainScreenState and MainScreenState.getInstance and MainScreenState.getInstance() ~= nil) or false })
