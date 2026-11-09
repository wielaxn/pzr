-- context: menu
-- Spec: spec/ui/options.md O7, O8. Derived getters and constant getters. Every setter is restored.
local core = getCore()
local function call(name, ...)
	local f = core[name]
	if f == nil then return "MISSING" end
	local ok, v = pcall(f, core, ...)
	if ok then return v end
	return "ERR"
end
local out = {}
-- iso cursor alpha for 0..6
local alphas, orig = {}, call("getIsoCursorVisibility")
for v = 0, 6 do call("setIsoCursorVisibility", v) alphas[#alphas + 1] = tostring(call("getIsoCursorAlpha")) end
call("setIsoCursorVisibility", orig)
out.iso_cursor_alpha = alphas
-- prone zombie range for 1..5
local ranges, orig2 = {}, call("getOptionIgnoreProneZombieRange")
for v = 1, 5 do call("setOptionIgnoreProneZombieRange", v) ranges[#ranges + 1] = tostring(call("getIgnoreProneZombieRange")) end
call("setOptionIgnoreProneZombieRange", orig2)
out.prone_range = ranges
-- font size real
local fs, orig3 = {}, call("getOptionFontSize")
for v = 1, 6 do call("setOptionFontSize", v) fs[#fs + 1] = tostring(call("getOptionFontSizeReal")) end
call("setOptionFontSize", orig3)
out.font_size_real = fs
out.screen_h = call("getScreenHeight")
-- constants
local rd = call("getOptionReloadDifficulty") call("setOptionReloadDifficulty", 1)
out.reload_difficulty_after_set1 = call("getOptionReloadDifficulty") call("setOptionReloadDifficulty", 2)
call("setOptionProgressBar", false) out.progress_bar_after_set_false = call("isOptionProgressBar") call("setOptionProgressBar", false)
-- simple clothing
local sc, orig4 = {}, call("getOptionSimpleClothingTextures")
for v = 1, 3 do call("setOptionSimpleClothingTextures", v) sc[#sc + 1] = tostring(call("isOptionSimpleClothingTextures", false)) .. "/" .. tostring(call("isOptionSimpleClothingTextures", true)) end
call("setOptionSimpleClothingTextures", orig4)
out.simple_clothing = sc
-- ambient volume: setter stores v, the sound manager always reports 1.0
local am = call("getOptionAmbientVolume") call("setOptionAmbientVolume", 3)
out.ambient_option_after_set3 = call("getOptionAmbientVolume")
out.ambient_manager = tostring(getSoundManager():getAmbientVolume())
call("setOptionAmbientVolume", am)
-- volumes as seen by the sound manager (no change made)
out.sound_option = call("getOptionSoundVolume") out.sound_manager = tostring(getSoundManager():getSoundVolume())
out.music_option = call("getOptionMusicVolume") out.music_manager = tostring(getSoundManager():getMusicVolume())
out.vehicle_option = call("getOptionVehicleEngineVolume") out.vehicle_manager = tostring(getSoundManager():getVehicleEngineVolume())
out.texture_compression = call("getOptionTextureCompression")
out.physics_hit_reaction = call("getOptionUsePhysicsHitReaction")
out.option_count = call("getOptionCount")
local first = call("getOptionByIndex", 0)
out.option0 = first ~= "ERR" and first ~= "MISSING" and (first:getName() .. "=" .. first:getValueAsString() .. ":" .. first:getType()) or tostring(first)
P.emit("options_side_effects", out)
