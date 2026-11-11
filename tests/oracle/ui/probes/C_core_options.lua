-- context: menu
-- Spec: spec/ui/core-and-misc-api.md N1 to N6 (interface step U5): the first part of C_core_misc_api.lua, the mode and platform answers, the small Core members and the performance settings, which the options screen reads. The
-- other rules of that script (sandbox, mods, maps, the survival guide) belong to the game start steps.
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return "ERR" end
local core, out = getCore(), {}
out.modes = { isClient = try(isClient), isServer = try(isServer), isMultiplayer = try(isMultiplayer), isDemo = try(isDemo), isDebugEnabled = try(isDebugEnabled), getDebug = try(getDebug),
	coreDebug = try(function() return core:getDebug() end), dedicated = try(function() return core:isDedicated() end) }
P.emit("core_modes", out.modes)
P.emit("core_platform", { steam = try(getSteamModeActive), deck = try(isSteamRunningOnSteamDeck), mac = try(isSystemMacOS), sep = try(getFileSeparator), stream = try(getStreamModeActive), quit_cooldown = try(isQuitCooldown) })
local zl = try(function() return core:getDefaultZoomLevels() end)
local levels = {}
if zl ~= "ERR" then for i = 0, zl:size() - 1 do levels[#levels + 1] = zl:get(i) end end
P.emit("core_misc", { zoom_levels = levels, bullet = try(function() return core:getBulletVersion() end), mic_indicator = try(function() return core:getMicVolumeIndicator() end),
	mic_error = try(function() return core:getMicVolumeError() end), server_voip = try(function() return core:getServerVOIPEnable() end), selected_map_before = tostring(try(function() return core:getSelectedMap() end)) })
try(function() core:setSelectedMap("PzrC_map") end)
P.emit("selected_map", { after = tostring(try(function() return core:getSelectedMap() end)) })
try(function() core:setSelectedMap(nil) end)
local perf = getPerformance()
local saved = try(function() return perf:getViewConeOpacity() end)
local clamp = {}
for _, v in ipairs({ -3, 0, 5, 9 }) do try(function() perf:setViewConeOpacity(v) end) clamp[#clamp + 1] = v .. "->" .. tostring(try(function() return perf:getViewConeOpacity() end)) end
try(function() perf:setViewConeOpacity(saved) end)
P.emit("perf", { fog = try(function() return perf:getFogQuality() end), water = try(function() return perf:getWaterQuality() end), puddles = try(function() return perf:getPuddlesQuality() end),
	lighting = try(function() return perf:getLightingFPS() end), ui = try(function() return perf:getUIRenderFPS() end), uncapped = try(function() return perf:isFramerateUncapped() end),
	cone_clamp = clamp, restored = try(function() return perf:getViewConeOpacity() end), sys_uncapped = try(function() return SystemDisabler.getUncappedFPS() end), sys_adv_sound = try(function() return SystemDisabler.getEnableAdvancedSoundOptions() end) })
