-- context: menu
-- Task VID0: the new game screen's preview video (spec/ui/video.md rules VD15 to VD18): where the video is drawn and which frame is on screen over
-- wall-clock time. Opens the solo screen, takes a picture about every 0.5 s for 12 s, picks the second mode for 8 s, and the first mode again for 8 s. The rows give the geometry
-- and the clock of each picture so the frames can be paired with a decode of the file.
local main = MainScreen.instance
local function center(el) return el:getAbsoluteX() + el:getWidth() / 2, el:getAbsoluteY() + el:getHeight() / 2 end
local function geometry(tag)
	local s = main.soloScreen
	local r = s and s.richText
	if not r then P.emit(tag, { missing = true }) return end
	P.emit(tag, { x = r:getAbsoluteX(), y = r:getAbsoluteY(), w = r:getWidth(), h = r:getHeight(), marginLeft = r.marginLeft, marginTop = r.marginTop,
		videoCount = r.videoCount, vx = r.videoX and r.videoX[1], vy = r.videoY and r.videoY[1], vw = r.videoW and r.videoW[1], vh = r.videoH and r.videoH[1],
		previewWidth = s.viewDimensions and s.viewDimensions.previewWidth, previewHeight = s.viewDimensions and s.viewDimensions.previewHeight,
		sw = Core.getInstance():getScreenWidth(), sh = Core.getInstance():getScreenHeight() })
end
local function series(prefix, seconds)
	local start = P.ms()
	local n = 0
	while P.ms() - start < seconds * 1000 do
		n = n + 1
		local name = string.format("%s%03d", prefix, n)
		P.emit("shot", { name = name, ms = P.ms() - start, abs = P.ms() })
		P.shot(name)
		P.waitMs(100)
	end
end
P.waitMs(3000)
local b = main.survivalOption
if b then local x, y = center(b) P.mouse(x, y + 1) P.waitMs(300) P.click(1) end
P.emit("click", { abs = P.ms() })
P.waitMs(1500)
geometry("geometry_first")
series("a", 12)
local s = main.soloScreen
if s and s.panels and s.panels[2] then s:onItemClick(s.panels[2], 0, 0) end
P.emit("pick_second", { abs = P.ms() })
P.waitMs(500)
geometry("geometry_second")
series("b", 8)
if s and s.panels and s.panels[1] then s:onItemClick(s.panels[1], 0, 0) end
P.emit("pick_first_again", { abs = P.ms() })
P.waitMs(500)
series("c", 8)
P.emit("done", {})
