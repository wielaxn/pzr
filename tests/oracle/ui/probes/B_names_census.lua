-- context: menu
-- Reads the engine names found by the call census that concern colours, textures, text, scaling and performance settings. Spec: textures X21-X25, fonts F30, scaling S14 S15 S17.
local function try(f, ...)
	local ok, v = pcall(f, ...)
	if ok then return v end
	return "ERR:" .. tostring(v)
end
local function num(v) if type(v) == "number" then return v end return tostring(v) end
-- colours
local c = Color.new(0.2, 0.4, 0.6, 0.8)
P.emit("color_floats", {r = num(try(c.getRedFloat, c)), g = num(try(c.getGreenFloat, c)), b = num(try(c.getBlueFloat, c)), a = num(try(c.getAlphaFloat, c))})
local d = Color.new(1, 0, 0, 0)
local dest = Color.new(0, 0, 0, 0)
local okI = pcall(function() c:interp(d, 0.25, dest) end)
P.emit("color_interp", {ok = okI, r = dest:getRedFloat(), g = dest:getGreenFloat(), b = dest:getBlueFloat(), a = dest:getAlphaFloat()})
local okE = pcall(function() c:interp(d, 2.0, dest) end)
P.emit("color_interp_extrapolate", {ok = okE, r = dest:getRedFloat(), g = dest:getGreenFloat(), b = dest:getBlueFloat(), a = dest:getAlphaFloat()})
local ic = ImmutableColor and try(function() return ImmutableColor.new(0.5, 0.25, 0.125, 1) end)
if ic and type(ic) ~= "string" then
	P.emit("immutable", {r = num(try(ic.getRedFloat, ic)), g = num(try(ic.getGreenFloat, ic)), b = num(try(ic.getBlueFloat, ic))})
end
local t = colorToTable(c)
P.emit("colorToTable", {r = t.r, g = t.g, b = t.b, a = t.a})
local s = safeColorToTable(nil)
P.emit("safeColorToTable_nil", {r = s.r, g = s.g, b = s.b, a = s.a})
local n = namedColorToTable("NoSuchColorZz")
P.emit("namedColorToTable_unknown", {r = n.r, g = n.g, b = n.b, a = n.a})
-- halo text colours
local function rgb(h) if h == nil then return "nil" end return tostring(h.r) .. "," .. tostring(h.g) .. "," .. tostring(h.b) end
local core = getCore()
pcall(function()
	local gc = core:getGoodHighlitedColor()
	P.emit("halo_colors", {good = rgb(try(HaloTextHelper.getGoodColor)), bad = rgb(try(HaloTextHelper.getBadColor)),
		goodOption = tostring(gc:getR()) .. "," .. tostring(gc:getG()) .. "," .. tostring(gc:getB()),
		white = rgb(try(HaloTextHelper.getColorWhite)), green = rgb(try(HaloTextHelper.getColorGreen)), red = rgb(try(HaloTextHelper.getColorRed))})
end)
pcall(function()
	local old = core:getGoodHighlitedColor()
	local saved = {old:getR(), old:getG(), old:getB()}
	old:set(0.5, 0.5, 0.5, 1)
	P.emit("halo_good_half", {rgb = rgb(try(HaloTextHelper.getGoodColor))})
	old:set(saved[1], saved[2], saved[3], 1)
end)
do local ok, err = pcall(function()
-- texture-related names
local item = getScriptManager():getItem("Base.Axe")
if item then
	local nt = try(item.getNormalTexture, item)
	P.emit("item_normal_texture", {found = type(nt) ~= "string", name = (type(nt) ~= "string" and nt) and nt:getName() or tostring(nt), w = (type(nt) ~= "string" and nt) and nt:getWidth() or -1,
		icons = try(function() return item:getIconsForTexture():size() end)})
end
P.emit("compression", {allow = try(core.allowOptionTextureCompression, core), option = try(core.getOptionTextureCompression, core)})
end)
if not ok then P.emit("section_error", {err = tostring(err)}) end end
do local ok, err = pcall(function()
-- zoom levels
local zl = core:getDefaultZoomLevels()
local zs = {}
for i = 0, zl:size() - 1 do zs[#zs + 1] = zl:get(i) end
P.emit("default_zoom_levels", {count = zl:size(), levels = zs})
end)
if not ok then P.emit("section_error", {err = tostring(err)}) end end
do local ok, err = pcall(function()
-- performance settings
local p = getPerformance()
if p == nil then P.emit("no_performance", {}) return end
P.emit("performance", {uiRenderFps = try(p.getUIRenderFPS, p), uncapped = try(p.isFramerateUncapped, p) and true or false, fog = try(p.getFogQuality, p), cone = try(p.getViewConeOpacity, p),
	puddles = try(p.getPuddlesQuality, p), water = try(p.getWaterQuality, p), lightFps = try(p.getLightingFPS, p), sysUncapped = try(SystemDisabler.getUncappedFPS) and true or false,
	framerate = try(p.getFramerate, p)})
local saved = {fog = p:getFogQuality(), cone = p:getViewConeOpacity(), light = p:getLightingFPS(), pud = p:getPuddlesQuality()}
local res = {}
pcall(function() p:setFogQuality(7) res.fog7 = p:getFogQuality() p:setFogQuality(-3) res.fogm3 = p:getFogQuality() end)
pcall(function() p:setViewConeOpacity(9) res.cone9 = p:getViewConeOpacity() p:setViewConeOpacity(-1) res.conem1 = p:getViewConeOpacity() end)
pcall(function() p:setLightingFPS(500) res.light500 = p:getLightingFPS() p:setLightingFPS(0) res.light0 = p:getLightingFPS() end)
pcall(function() p:setPuddlesQuality(5) res.pud5 = p:getPuddlesQuality() end)
P.emit("performance_clamps", res)
pcall(function() p:setFogQuality(saved.fog) p:setViewConeOpacity(saved.cone) p:setLightingFPS(saved.light) p:setPuddlesQuality(saved.pud) end)
end)
if not ok then P.emit("section_error", {err = tostring(err)}) end end
do local ok, err = pcall(function()
-- clamp helpers
P.emit("pzmath", {a = try(PZMath.clampFloat, 5, 0, 1), b = try(PZMath.clampFloat, -5, 0, 1), c = try(PZMath.clampFloat, 0.5, 0, 1), d = try(PZMath.clamp_01, 1.5), e = try(PZMath.clamp_01, -1.5), f = try(PZMath.clamp_01, 0.25),
	g = try(PZMath.clampFloat, 3, 4, 2)})
end)
if not ok then P.emit("section_error", {err = tostring(err)}) end end
