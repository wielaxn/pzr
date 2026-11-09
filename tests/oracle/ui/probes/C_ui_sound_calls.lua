-- context: menu
-- Spec: spec/ui/ui-sounds.md U1 to U3, U6. playUISound return values for known / unknown / empty names, isPlayingUISound by name and handle right after the call and
-- after a pause, stopUISound, the mute flag. The harness silences the audio; the calls are real.
local sm = getSoundManager()
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return "ERR" end
local out = {}
out.muted_initial = try(function() return sm:isUiSoundMuted() end)
local function play(name) return try(function() return sm:playUISound(name) end) end
local h = play("UIActivateButton")
out.known_type = type(h) out.known_nonzero = (h ~= 0 and h ~= "ERR")
out.playing_by_name = try(function() return sm:isPlayingUISound("UIActivateButton") end)
out.playing_by_handle = try(function() return sm:isPlayingUISound(h) end)
out.unknown = play("PzrC_NoSuchSound")
out.empty = play("")
out.nilname = (function() local ok, v = pcall(function() return sm:playUISound(nil) end) if ok then return v end return "ERR" end)()
local h2 = play("UIClickToStart")
out.click_to_start_nonzero = (h2 ~= 0 and h2 ~= "ERR")
out.non_ui_category = play("ZombieBiteMale") -- a sound script that is not category UI (0 if the name does not exist)
try(function() sm:stopUISound(h) end)
P.wait(2)
out.playing_after_stop = try(function() return sm:isPlayingUISound(h) end)
-- mute
try(function() sm:setUiSoundMuted(true) end)
out.muted_now = try(function() return sm:isUiSoundMuted() end)
out.play_while_muted = play("UIActivateButton")
try(function() sm:setUiSoundMuted(false) end)
out.muted_restored = try(function() return sm:isUiSoundMuted() end)
-- two calls in one frame give two different handles
local a, b = play("UIToggleTickBox"), play("UIToggleTickBox")
out.two_handles_differ = (a ~= b)
-- emitter object
local em = try(function() return sm:getUIEmitter() end)
out.emitter = (em ~= "ERR" and em ~= nil)
out.emitter_playing = em ~= "ERR" and try(function() return em:isPlaying(a) end) or "n/a"
P.wait(60)
out.after_60_frames = try(function() return sm:isPlayingUISound("UIToggleTickBox") end)
P.emit("ui_sound_calls", out)
