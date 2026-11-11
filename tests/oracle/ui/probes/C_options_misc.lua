-- context: menu
-- Spec: spec/ui/options.md O11, O16; spec/ui/core-and-misc-api.md (interface step U5). The small names of the options step on a fresh profile: the settings folder of the
-- server settings manager, the lists of saves, mods and presets, the record devices, the flags of the system disabler, the screen modes, and what the global `log` does.
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return "ERR:" .. tostring(v) end
local function shape(v)
	local t = type(v)
	if t == "table" then
		local n, first = 0, nil
		for k, x in pairs(v) do n = n + 1 if first == nil then first = tostring(x) end end
		return { type = t, n = n, len = #v, first = first }
	elseif t == "userdata" then
		local size = try(function() return v:size() end)
		return { type = t, text = tostring(v), size = size }
	end
	return { type = t, text = tostring(v) }
end
P.emit("u5_settings_folder", { folder = try(function() return getServerSettingsManager():getSettingsFolder() end), count = try(function() return getServerSettingsManager():getSettingsCount() end) })
P.emit("u5_full_save_dirs", shape(try(getFullSaveDirectoryTable)))
P.emit("u5_mod_dirs", shape(try(getModDirectoryTable)))
P.emit("u5_sandbox_presets", shape(try(getSandboxPresets)))
P.emit("u5_record_devices", shape(try(function() return VoiceManager.RecordDevices() end)))
P.emit("u5_system_disabler", { uncapped = try(SystemDisabler.getUncappedFPS), advanced = try(SystemDisabler.getEnableAdvancedSoundOptions) })
P.emit("u5_steam", { overlay = try(isSteamOverlayEnabled), user = shape(try(getCurrentUserSteamID)) })
local modes = try(function() return getCore():getScreenModes() end)
local all = {}
if type(modes) == "table" then for i = 1, #modes do all[i] = modes[i] end end
P.emit("u5_screen_modes_all", all)
P.emit("u5_support_res", { r1280 = try(function() return getCore():supportRes(1280, 720) end), r999 = try(function() return getCore():supportRes(999, 777) end) })
P.emit("u5_log_call", { general = try(function() return log(DebugType.General, "pzr_u5 probe line") end), type_text = tostring(DebugType.General) })
P.emit("u5_option_count", { n = getCore():getOptionCount(), first = getCore():getOptionByIndex(0):getName(), type = getCore():getOptionByIndex(0):getType(), last = getCore():getOptionByIndex(getCore():getOptionCount() - 1):getName() })
local names = {}
for i = 0, getCore():getOptionCount() - 1 do names[#names + 1] = getCore():getOptionByIndex(i):getName() .. ":" .. getCore():getOptionByIndex(i):getType() end
P.emit("u5_option_list", names)
local bad = {}
for _, n in ipairs({ "getOptionActionProgressBarSize", "getOptionFontSizeReal", "getOptionZoomLevels2x", "getOptionVoiceRecordDevice", "getRealOptionSoundVolume", "getOptionControllerButtonStyleString", "getOptionLanguageName", "getMpTextColor", "getObjectHighlitedColor" }) do
	bad[n] = tostring(try(function() return getCore()[n](getCore()) end))
end
P.emit("u5_derived", bad)
local colour = getCore():getObjectHighlitedColor()
P.emit("u5_colour", { r = colour:getR(), g = colour:getG(), b = colour:getB(), a = colour:getA() })
