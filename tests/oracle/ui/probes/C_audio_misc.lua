-- context: world
-- Spec: spec/ui/core-and-misc-api.md N18. Condition without sound, playSoundLocal return, break sound storage, music intensity trigger. Sound is off in the oracle client, so only return types and stored values are checked.
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return "ERR" end
local p = getPlayer()
local out = {}
local item = try(instanceItem, "Base.Axe")
if item ~= "ERR" and item ~= nil then
	local cmax = try(function() return item:getConditionMax() end)
	out.cmax = cmax
	try(function() item:setConditionNoSound(2) end) out.after2 = try(function() return item:getCondition() end)
	try(function() item:setConditionNoSound(-5) end) out.after_neg = try(function() return item:getCondition() end) out.broken0 = try(function() return item:isBroken() end)
	try(function() item:setConditionNoSound(cmax + 50) end) out.after_big = try(function() return item:getCondition() end)
	try(function() item:setCondition(1) end) out.after_set1 = try(function() return item:getCondition() end)
end
out.play_local = type(try(function() return p:playSoundLocal("PzrC_NoSuchSound") end))
out.play_local_value = try(function() return p:playSoundLocal("PzrC_NoSuchSound") end)
P.emit("audio_condition", out)
local sq = p:getCurrentSquare()
local th = nil
pcall(function() th = IsoThumpable.new(getCell(), sq, "walls_exterior_wooden_01_0", false, {}) end)
if th then
	try(function() th:setBreakSound("PzrC_break") end)
	P.emit("audio_break_sound", { got = try(function() return th:getBreakSound() end) })
end
P.emit("audio_music", { trigger = try(function() p:triggerMusicIntensityEvent("PzrC_NoSuchEvent") return "ok" end),
	check = try(function() MusicIntensityConfig.getInstance():checkHealthPanelVisible(p) return "ok" end),
	listener = try(function() GameSounds.fix3DListenerPosition(true) return "ok" end) })
