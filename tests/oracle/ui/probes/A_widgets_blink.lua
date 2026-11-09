-- context: menu
-- Rule W13: blink alpha per frame and the synced icon index timeline (first player's counter, 1.5 s period).
local lock = getPerformance():getFramerate()
local rows = {}
local t0 = getTimestampMs()
local idxChanges, lastIdx = {}, UIManager.getSyncedIconIndex(0, 1000)
for i = 1, 400 do
	P.wait(1)
	if i <= 90 then rows[#rows + 1] = string.format("%.4f", UIManager.getBlinkAlpha(0)) end
	local idx = UIManager.getSyncedIconIndex(0, 1000)
	if idx ~= lastIdx then idxChanges[#idxChanges + 1] = (getTimestampMs() - t0) .. "ms:" .. idx; lastIdx = idx end
end
P.emit("blink_alpha_first_90_frames", { lockFPS = lock, alpha = rows })
P.emit("synced_index_changes", idxChanges)
P.emit("other_players", { a1 = UIManager.getBlinkAlpha(1), outOfRange = UIManager.getBlinkAlpha(7), sameIndex = UIManager.getSyncedIconIndex(3, 1000) == UIManager.getSyncedIconIndex(0, 1000), modulo = UIManager.getSyncedIconIndex(0, 3) })
P.emit("reset", { r = UIManager.resetSyncedIconIndex(0), after = UIManager.getSyncedIconIndex(0, 1000) })
