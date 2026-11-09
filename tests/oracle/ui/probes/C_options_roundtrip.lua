-- context: menu
-- Spec: spec/ui/options.md O3, O5, table of keys. For each plain option: read the stored value, set another legal value, read back, restore, read back.
-- Only setters without side effects on sound, display or voice are used; nothing calls saveOptions(), so options.ini is not written by this probe.
-- Each row: key, getter, setter, kind, test value.
local core = getCore()
local rows = {
	{ "bloodDecals", "getOptionBloodDecals", "setOptionBloodDecals", "i", 3 },
	{ "fontSize", "getOptionFontSize", "setOptionFontSize", "i", 3 },
	{ "moodleSize", "getOptionMoodleSize", "setOptionMoodleSize", "i", 2 },
	{ "sidebarSize", "getOptionSidebarSize", "setOptionSidebarSize", "i", 2 },
	{ "actionProgressBarSize", "getOptionActionProgressBarSize", "setOptionActionProgressBarSize", "i", 3 },
	{ "clockFormat", "getOptionClockFormat", "setOptionClockFormat", "i", 2 },
	{ "clockSize", "getOptionClockSize", "setOptionClockSize", "i", 1 },
	{ "iso_cursor", "getIsoCursorVisibility", "setIsoCursorVisibility", "i", 2 },
	{ "renderPrecipitation", "getOptionRenderPrecipitation", "setOptionRenderPrecipitation", "i", 3 },
	{ "searchModeOverlayEffect", "getOptionSearchModeOverlayEffect", "setOptionSearchModeOverlayEffect", "i", 4 },
	{ "ignoreProneZombieRange", "getOptionIgnoreProneZombieRange", "setOptionIgnoreProneZombieRange", "i", 5 },
	{ "maxTextureSize", "getOptionMaxTextureSize", "setOptionMaxTextureSize", "i", 3 },
	{ "uiRenderFPS", "getOptionUIRenderFPS", "setOptionUIRenderFPS", "i", 30 },
	{ "maxActiveRagdolls", "getMaxActiveRagdolls", "setMaxActiveRagdolls", "i", 10 },
	{ "simpleClothingTextures", "getOptionSimpleClothingTextures", "setOptionSimpleClothingTextures", "i", 3 },
	{ "autoDrink", "getOptionAutoDrink", "setOptionAutoDrink", "b", false },
	{ "rackProgress", "getOptionRackProgress", "setOptionRackProgress", "b", false },
	{ "clock24Hour", "getOptionClock24Hour", "setOptionClock24Hour", "b", false },
	{ "doVideoEffects", "getOptionDoVideoEffects", "setOptionDoVideoEffects", "b", false },
	{ "colorblindPatterns", "getOptionColorblindPatterns", "setOptionColorblindPatterns", "b", true },
	{ "contextMenuFont", "getOptionContextMenuFont", "setOptionContextMenuFont", "s", "Large" },
	{ "inventoryFont", "getOptionInventoryFont", "setOptionInventoryFont", "s", "Small" },
	{ "chatFontSize", "getOptionChatFontSize", "setOptionChatFontSize", "s", "large" },
	{ "measurementsFormat", "getOptionMeasurementFormat", "setOptionMeasurementFormat", "s", "Imperial" },
	{ "cycleContainerKey", "getOptionCycleContainerKey", "setOptionCycleContainerKey", "s", "control" },
	{ "screenFilter(text)", "getOptionScreenFilter", "setOptionScreenFilter", "s", "linear" },
	{ "chatFadeTime", "getOptionChatFadeTime", "setOptionChatFadeTime", "d", 2.5 },
	{ "precipitationSpeedMultiplier", "getOptionPrecipitationSpeedMultiplier", "setOptionPrecipitationSpeedMultiplier", "d", 0.5 },
}
local function call(name, ...)
	local f = core[name]
	if f == nil then return "MISSING" end
	local ok, v = pcall(f, core, ...)
	if ok then return v end
	return "ERR"
end
local res = {}
for _, r in ipairs(rows) do
	local key, g, s, kind, test = r[1], r[2], r[3], r[4], r[5]
	local orig = call(g)
	call(s, test)
	local changed = call(g)
	call(s, orig)
	local back = call(g)
	res[#res + 1] = { key, tostring(orig), tostring(changed), tostring(back), type(orig) }
end
P.emit("options_roundtrip", res)
-- screenFilter side value
local sf = call("getScreenFilter")
P.emit("screen_filter", { filter = tostring(sf) })
-- array options: single context menu per player, auto zoom per player
local arr = {}
for p = 0, 3 do arr[#arr + 1] = tostring(call("getOptionSingleContextMenu", p)) .. "/" .. tostring(call("getAutoZoom", p)) end
P.emit("player_arrays", arr)
