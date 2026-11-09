-- context: menu
-- Spec: spec/ui/boot-and-flow.md B20 (frame cap) and spec/ui/options.md O12. Measures the main-menu update rate over 5 seconds and reads the cap options.
local c = 0
Events.OnFETick.Add(function() c = c + 1 end)
local t0 = P.ms()
P.waitMs(5000)
local t1 = P.ms()
local perf = getPerformance()
local core = getCore()
local function try(f) local ok, v = pcall(f) if ok then return v end return "ERR" end
P.emit("menu_frame_rate", {
	fetick = c, ms = t1 - t0, per_s = c * 1000 / (t1 - t0),
	cap = try(function() return perf:getFramerate() end),
	uncapped = try(function() return perf:isFramerateUncapped() end),
	vsync = try(function() return core:getOptionVSync() end),
	avg_fps = try(getAverageFPS),
	ui_fps = try(function() return perf:getUIRenderFPS() end),
	ui_fbo = try(function() return core:getOptionUIFBO() end),
	ui_render_fps_option = try(function() return core:getOptionUIRenderFPS() end),
	lighting_fps = try(function() return perf:getLightingFPS() end),
})
