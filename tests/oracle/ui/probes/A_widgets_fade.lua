-- context: world
-- Rules W10, W11, W12: global fade counter per frame, per-player fade counter, overlay screenshots.
P.wait(30)
local lock = getPerformance():getFramerate()
local function sample(n, tag)
	local rows = {}
	for i = 1, n do
		P.wait(1)
		rows[#rows + 1] = UIManager.getFadeInTime() .. "/" .. UIManager.getFadeInTimeMax() .. "/" .. string.format("%.4f", UIManager.getFadeAlpha()) .. "/" .. tostring(UIManager.isFadingOut())
	end
	P.emit(tag, { lockFPS = lock, rows = rows })
end
UIManager.FadeOut(1)
P.emit("after_FadeOut_1", { time = UIManager.getFadeInTime(), max = UIManager.getFadeInTimeMax(), out = UIManager.isFadingOut() })
sample(16, "global_fadeout_samples")
P.shot("fade_global_mid")
sample(60, "global_fadeout_tail")
UIManager.FadeIn(0.5)
P.emit("after_FadeIn_0_5", { time = UIManager.getFadeInTime(), max = UIManager.getFadeInTimeMax(), out = UIManager.isFadingOut() })
sample(40, "global_fadein_samples")
UIManager.FadeIn(1.9)
P.emit("after_FadeIn_1_9", { max = UIManager.getFadeInTimeMax() })
UIManager.FadeIn(0, 1)    -- per player: seconds are truncated to an integer before scaling
P.emit("player_fade_in_1", { alpha = UIManager.getFadeAlpha(0) })
local rows = {}
for i = 1, 20 do P.wait(1); rows[#rows + 1] = string.format("%.4f", UIManager.getFadeAlpha(0)) end
P.emit("player_fadein_samples", rows)
UIManager.FadeOut(0, 2)
rows = {}
for i = 1, 20 do P.wait(1); rows[#rows + 1] = string.format("%.4f", UIManager.getFadeAlpha(0)) end
P.emit("player_fadeout_samples", rows)
P.shot("fade_player_mid")
UIManager.setFadeTime(0, 0); UIManager.FadeIn(0, 0)
UIManager.FadeIn(0.1)
P.wait(20)
