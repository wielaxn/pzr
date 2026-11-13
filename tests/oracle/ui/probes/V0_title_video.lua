-- context: menu
-- Task VID0: the title screen's video over time (spec/ui/video.md rules VD11 to VD14): a picture about every 0.4 s for 75 s with the
-- game's own clock, so the video's loop point and the picture's size and place can be read from the pictures.
P.waitMs(3000)
P.emit("video_option", { doVideoEffects = Core.getInstance():getOptionDoVideoEffects(), w = Core.getInstance():getScreenWidth(), h = Core.getInstance():getScreenHeight() })
local start = P.ms()
local n = 0
while P.ms() - start < 75000 do
	n = n + 1
	local name = string.format("t%03d", n)
	P.emit("shot", { name = name, ms = P.ms() - start })
	P.shot(name)
	P.waitMs(250)
end
P.emit("done", { shots = n })
